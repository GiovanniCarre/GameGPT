use crate::economy::Economy;
use crate::nation::Nation;
use chrono::{Datelike, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::time::Duration as WallDuration;

pub const SPEEDS: [u32; 4] = [1, 8, 24, 168];
/// Ancienne accélération, convertie en ×8 au chargement des sauvegardes.
pub const LEGACY_FAST_SPEED: u32 = 6;
/// Version des règles avec laquelle une partie a été créée : carte (provinces et villes) et système militaire.
/// 2 : carte GameGPT. 3 : assauts de province, sans munitions ni carburant. 4 : divisions et front par province. 5 : zones militaires et armées.
/// Une partie d’une autre version est refusée.
pub const MAP_VERSION: u32 = 5;
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Country {
    pub code: String,
    pub name: String,
    pub continent: String,
    pub population: f64,
    pub feature_id: u32,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Game {
    pub schema_version: u32,
    pub country: Option<Country>,
    pub elapsed_hours: u64,
    pub speed: u32,
    pub running: bool,
    pub revision: u64,
    #[serde(default)]
    pub economy: Option<Economy>,
    #[serde(default)]
    pub nation: Option<Nation>,
    #[serde(default)]
    pub map_version: u32,
    /// Jour de départ du scénario (AAAA-MM-JJ) ; vide pour le 1er janvier 2026.
    #[serde(default)]
    pub start_date: String,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            schema_version: 3,
            country: None,
            elapsed_hours: 0,
            speed: 1,
            running: false,
            revision: 0,
            economy: None,
            nation: None,
            map_version: MAP_VERSION,
            start_date: String::new(),
        }
    }
}
impl Game {
    pub fn origin(&self) -> chrono::DateTime<Utc> {
        crate::scenarios::origin(&self.start_date)
    }
    pub fn date(&self) -> String {
        let start = self.origin();
        (start + Duration::hours(self.elapsed_hours as i64))
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    }
    pub fn advance(&mut self, hours: u64) {
        let start = self.origin();
        for _ in 0..hours {
            if self.nation.as_ref().is_some_and(|n|n.institutions.ended()){self.running=false;break;}
            let previous = start + Duration::hours(self.elapsed_hours as i64);
            self.elapsed_hours += 1;
            if let Some(economy) = self.economy.as_mut() {
                let year = previous.year();
                let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
                let hours_year=if leap {8784.} else {8760.};
                if let (Some(nation),Some(country))=(self.nation.as_mut(),self.country.as_ref()) {
                    nation.tick(economy,&country.code,self.elapsed_hours,hours_year);
                }
                economy.tick(self.elapsed_hours, hours_year);
                if self.nation.as_ref().is_some_and(|n|n.institutions.ended()){self.running=false;}
                let now = previous + Duration::hours(1);
                if now.month() != previous.month() {
                    economy.record(self.elapsed_hours);
                }
                if now.year() != year {
                    economy.start_year(now.year());
                }
            }
        }
        if hours > 0 {
            self.revision += 1;
        }
    }
}
#[derive(Clone,Default)]
pub struct Clock {
    fraction: f64,
}
impl Clock {
    pub fn reset(&mut self) {
        self.fraction = 0.0;
    }
    pub fn due_hours(&mut self, game: &Game, elapsed: WallDuration) -> u64 {
        if !game.running || game.country.is_none() {
            return 0;
        }
        self.fraction += elapsed.as_secs_f64() * f64::from(game.speed);
        let hours = self.fraction.floor() as u64;
        self.fraction -= hours as f64;
        hours
    }
    pub fn tick(&mut self, game: &mut Game, elapsed: WallDuration) -> u64 {
        let hours=self.due_hours(game,elapsed);game.advance(hours);hours
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn economic_game() -> Game {
        let profiles: Vec<crate::economy::Profile> =
            serde_json::from_str(include_str!("../../public/data/economy-profiles.json")).unwrap();
        Game {
            economy: Some(Economy::new(
                profiles.into_iter().find(|p| p.code == "FRA").unwrap(),
            )),
            ..active()
        }
    }
    #[test]
    fn acceleration_preserves_economic_hourly_results_and_pause() {
        let mut batch = economic_game();
        let mut hourly = batch.clone();
        batch.advance(744);
        for _ in 0..744 {
            hourly.advance(1);
        }
        let a = batch.economy.as_ref().unwrap();
        let b = hourly.economy.as_ref().unwrap();
        assert_eq!(a.real_gdp, b.real_gdp);
        assert_eq!(a.debt, b.debt);
        assert_eq!(a.history.len(), 2);
        batch.running = false;
        Clock::default().tick(&mut batch, WallDuration::from_secs(50));
        assert_eq!(batch.economy.as_ref().unwrap().debt, b.debt);
    }
    #[test]
    fn closing_year_keeps_flows_and_debt_reconciled() {
        let mut g = economic_game();
        g.advance(8760);
        let e = g.economy.as_ref().unwrap();
        assert_eq!(e.ledger.year, 2027);
        assert_eq!(e.ledger.receipts, 0.);
        assert_eq!(e.completed_years.len(), 1);
        let closed = &e.completed_years[0];
        assert_eq!(closed.year, 2026);
        assert!(closed.receipts > 0.);
        assert!(
            (e.debt - closed.opening_debt - e.cash + closed.opening_cash - closed.spending
                + closed.receipts)
                .abs()
                < 0.0001
        );
    }
    #[test]
    fn save_roundtrip_preserves_future_law_and_economy() {
        let mut g = economic_game();
        g.advance(13);
        let mut p = g.economy.as_ref().unwrap().policy.clone();
        p.vat = 25.;
        g.economy.as_mut().unwrap().queue(p.clone(), 13).unwrap();
        let bytes = serde_json::to_vec(&g).unwrap();
        let mut restored: Game = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            restored.economy.as_ref().unwrap().debt,
            g.economy.as_ref().unwrap().debt
        );
        restored.advance(11);
        assert_eq!(restored.economy.as_ref().unwrap().policy, p);
        assert!(restored.economy.as_ref().unwrap().pending.is_none());
    }
    fn active() -> Game {
        Game {
            country: Some(Country::default()),
            running: true,
            ..Game::default()
        }
    }
    #[test]
    fn starts_on_january_first_and_crosses_calendar_boundaries() {
        let mut game = Game::default();
        assert_eq!(game.date(), "2026-01-01T00:00:00Z");
        game.advance(24 * 31);
        assert_eq!(game.date(), "2026-02-01T00:00:00Z");
        game.advance(24 * 28);
        assert_eq!(game.date(), "2026-03-01T00:00:00Z");
        game.advance(24 * 306);
        assert_eq!(game.date(), "2027-01-01T00:00:00Z");
    }
    #[test]
    fn ticks_only_full_hours_and_obeys_pause_and_speed() {
        let mut game = active();
        let mut clock = Clock::default();
        assert_eq!(clock.tick(&mut game, WallDuration::from_millis(500)), 0);
        assert_eq!(clock.tick(&mut game, WallDuration::from_millis(500)), 1);
        game.running = false;
        assert_eq!(clock.tick(&mut game, WallDuration::from_secs(10)), 0);
        assert_eq!(game.elapsed_hours, 1);
        clock.reset();
        game.running = true;
        game.speed = 24;
        assert_eq!(clock.tick(&mut game, WallDuration::from_secs(1)), 24);
        assert_eq!(game.elapsed_hours, 25);
    }
    #[test]
    fn no_country_means_no_simulation() {
        let mut game = Game {
            running: true,
            ..Game::default()
        };
        assert_eq!(
            Clock::default().tick(&mut game, WallDuration::from_secs(100)),
            0
        );
    }
    #[test]
    fn leap_day_and_all_speeds_keep_hourly_steps() {
        let mut leap = active();
        leap.advance(24 * (365 + 365 + 31 + 28));
        assert_eq!(leap.date(), "2028-02-29T00:00:00Z");
        leap.advance(24);
        assert_eq!(leap.date(), "2028-03-01T00:00:00Z");
        for speed in SPEEDS {
            let mut game = active();
            game.speed = speed;
            assert_eq!(
                Clock::default().tick(&mut game, WallDuration::from_secs(1)),
                u64::from(speed)
            );
            assert_eq!(game.elapsed_hours, u64::from(speed));
        }
    }
}
