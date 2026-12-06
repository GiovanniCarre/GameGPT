mod clock;
mod economy;
mod leaders;
mod nation;
mod presidency;
mod electricity;
mod institutions;
mod military;
mod society;
mod political;
mod europe;
mod appointments;
mod world;
mod operations;
mod operations_sim;
mod tactics;
mod personnel;
mod force_plan;
mod settlements;
mod development;
mod counterpowers;
mod alliances;
mod city_battles;
mod fronts;
mod military_ai;
mod country_ai;
mod world_ai;
mod diplomacy;
mod war_reports;mod war_economy;mod spatial;mod provinces;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{StatusCode,HeaderMap},
    response::{IntoResponse,Response},
    body::Bytes,
    routing::{get, post},
};
use chrono::Datelike;
use clock::{Clock, Country, Game, SPEEDS};
use economy::{Economy, Policy, Profile};
use nation::{Action, Nation, Region, RegionCatalog};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Clone)]
struct Runtime {
    engine_id: String,
    game: Game,
    clock: Clock,
    last_tick: Instant,
    last_client: Instant,
    last_save: Instant,
    saved: bool,
    persistence_error: Option<String>,
    idle_paused: bool,
    snapshot_cache: Option<(String,Bytes)>,
    save_requested: bool,
    saving: bool,
    last_saved_revision: u64,
    completed_save_revision: u64,
    last_saved_hour: Option<u64>,
}
#[derive(Clone)]
struct AppState {
    runtime: Arc<Mutex<Runtime>>,
    countries: Arc<Vec<Country>>,
    profiles: Arc<Vec<Profile>>,
    regions: Arc<Vec<Region>>,
    cities: Arc<Value>,
    save_path: PathBuf,
}
type ApiResult = Result<Json<Value>, (StatusCode, Json<Value>)>;
const AUTOSAVE_INTERVAL: Duration = Duration::from_secs(30);

fn snapshot(runtime: &Runtime) -> Json<Value> {
    let economy_view=runtime.game.economy.as_ref().map(|e|{
        let mut view=e.view();
        if let Some(n)=runtime.game.nation.as_ref(){view["gdp_per_capita"]=json!(e.gdp()*1e6/n.demography.population.max(1.));}
        view
    });
    let mut view=json!({ "engine_id": runtime.engine_id, "has_game": runtime.game.country.is_some(), "country": runtime.game.country, "leader":runtime.game.country.as_ref().map(|c|head_of_state(c,runtime.game.nation.as_ref())), "date": runtime.game.date(), "elapsed_hours": runtime.game.elapsed_hours, "running": runtime.game.running, "speed": runtime.game.speed, "revision": runtime.game.revision, "saved": runtime.saved, "saving":runtime.saving||runtime.save_requested,"last_saved_hour":runtime.last_saved_hour, "persistence_error": runtime.persistence_error, "idle_paused": runtime.idle_paused, "economy":economy_view, "nation":runtime.game.nation });
    if let Some(n)=runtime.game.nation.as_ref(){
        // Mémoire interne anti-répétition des conseillers : inutile à l’interface.
        if let Some(p)=view["nation"]["presidency"].as_object_mut(){p.remove("signals");}
        if n.counterpowers.regime=="empire"&&!n.counterpowers.country_name.is_empty(){view["country"]["name"]=json!(n.counterpowers.country_name);}
        if let Some(e)=runtime.game.economy.as_ref(){let (min,max)=n.operations.personnel_bounds(n,e,runtime.game.elapsed_hours);view["nation"]["operations"]["personnel_bounds"]=json!({"min":min,"max":max});view["nation"]["operations"]["force_plan_view"]=n.operations.force_plan_view(n,e,runtime.game.elapsed_hours);}
        let player=runtime.game.country.as_ref().map(|c|c.code.as_str()).unwrap_or("");
        let visible=|country:&str|country==player||n.relations.iter().any(|r|r.code==country&&r.alliance)||n.operations.campaigns.iter().any(|c|c.active&&((c.a==player&&c.b==country)||(c.b==player&&c.a==country)));
        if let Some(groups)=view["nation"]["operations"]["groups"].as_array_mut(){for g in groups{
            let on_map=visible(g["country"].as_str().unwrap_or(""));
            if let Some(history)=g["movement_history"].as_array_mut(){if !on_map{history.clear();}else if history.len()>24{let excess=history.len()-24;history.drain(..excess);}}
        }}
    }
    Json(view)
}
pub(crate) fn head_of_state(country:&Country,nation:Option<&Nation>)->Value{
    let mut leader=leaders::leader(&country.code,&country.continent);
    if let Some(n)=nation{if n.counterpowers.regime!="republic"{leader["title"]=json!(if n.counterpowers.regime=="empire"{"Empereur"}else{"Roi"});if !n.counterpowers.royal_name.is_empty(){leader["name"]=json!(n.counterpowers.royal_name);}}}
    leader
}
fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": message })))
}
fn persist(_state: &AppState, runtime: &mut Runtime) {
    runtime.saved=false;runtime.save_requested=true;
}
fn start_save_worker(state:AppState){
    std::thread::spawn(move || loop{
        std::thread::sleep(Duration::from_millis(100));
        let job={let mut r=state.runtime.lock().unwrap();if !r.save_requested{None}else{
            r.save_requested=false;r.saving=true;Some((r.game.clone(),r.game.revision))
        }};
        let Some((game,revision))=job else{continue;};
        let result=(||->Result<(),Box<dyn std::error::Error>>{
            use std::io::Write;
            if let Some(parent)=state.save_path.parent(){fs::create_dir_all(parent)?;}
            let temp=state.save_path.with_extension("tmp");
            let file=fs::File::create(&temp)?;let mut writer=std::io::BufWriter::new(file);
            serde_json::to_writer(&mut writer,&game)?;writer.flush()?;writer.get_ref().sync_all()?;drop(writer);
            // Windows can temporarily lock the destination while it is being read.
            for attempt in 0..5{match fs::rename(&temp,&state.save_path){Ok(())=>return Ok(()),Err(_) if attempt<4=>std::thread::sleep(Duration::from_millis(50)),Err(err)=>return Err(err.into())}}
            Ok(())
        })();
        let mut r=state.runtime.lock().unwrap();r.saving=false;r.completed_save_revision=revision;
        if result.is_ok(){r.last_saved_revision=revision;r.last_saved_hour=Some(game.elapsed_hours);r.persistence_error=None;r.saved=r.game.revision==revision;}
        else{r.saved=false;r.persistence_error=Some("La sauvegarde locale a échoué. La sauvegarde précédente est conservée ; vérifiez le disque et réessayez.".into());}
        r.last_save=Instant::now();
    });
}
async fn wait_for_save(state:&AppState,revision:u64)->Result<(),(StatusCode,Json<Value>)>{
    let started=Instant::now();
    loop{
        {let r=state.runtime.lock().unwrap();
            if r.last_saved_revision>=revision{return Ok(());}
            if r.completed_save_revision>=revision&&r.persistence_error.is_some(){return Err(error(StatusCode::INTERNAL_SERVER_ERROR,r.persistence_error.as_deref().unwrap()));}
        }
        if started.elapsed()>Duration::from_secs(30){return Err(error(StatusCode::REQUEST_TIMEOUT,"La sauvegarde prend plus de temps que prévu. Attendez sa confirmation avant de fermer le jeu."));}
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
async fn health() -> Json<Value> {
    Json(
        json!({ "status": "ok", "engine": "GameGPT", "version": env!("CARGO_PKG_VERSION"), "simulation": "hourly_nation" }),
    )
}
// Même étiquette pour le sondage et les réponses aux commandes : le client n’a pas à retélécharger l’état qu’il vient de recevoir.
fn snapshot_tag(runtime:&Runtime)->String{format!("\"{}-{}-{}-{}-{}-{}-{:?}\"",runtime.engine_id,runtime.game.revision,runtime.saved,runtime.idle_paused,runtime.persistence_error.is_some(),runtime.saving || runtime.save_requested,runtime.last_saved_hour)}
async fn get_game(State(state): State<AppState>,headers:HeaderMap) -> Response {
    let mut runtime = state.runtime.lock().unwrap();
    runtime.last_client = Instant::now();
    let tag=snapshot_tag(&runtime);
    if headers.get("if-none-match").and_then(|v|v.to_str().ok())==Some(tag.as_str()){return (StatusCode::NOT_MODIFIED,[("etag",tag)]).into_response();}
    if let Some((key,body))=&runtime.snapshot_cache{if key==&tag{return ([("content-type","application/json".to_owned()),("etag",tag)],body.clone()).into_response();}}
    // La vue JSON est déjà une copie indépendante : inutile de cloner toute la partie avant.
    // Seule l'écriture du texte, la partie la plus longue, se fait hors du verrou.
    let view=snapshot(&runtime).0;drop(runtime);
    let body=Bytes::from(serde_json::to_vec(&view).expect("JSON snapshot serialization"));
    state.runtime.lock().unwrap().snapshot_cache=Some((tag.clone(),body.clone()));
    ([("content-type","application/json".to_owned()),("etag",tag)],body).into_response()
}
async fn country_report(State(state): State<AppState>, Path(code): Path<String>) -> ApiResult {
    let country = state.countries.iter().find(|c| c.code == code)
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "Aucun profil économique disponible pour ce territoire."))?;
    let r = state.runtime.lock().unwrap();
    let live = r.game.country.as_ref().is_some_and(|c| c.code == code) && r.game.economy.is_some();
    let historical;
    let economy = if live {
        r.game.economy.as_ref().unwrap()
    } else {
        let profile = state.profiles.iter().find(|p| p.code == code)
            .ok_or_else(|| error(StatusCode::NOT_FOUND, "Profil économique indisponible."))?;
        historical = Economy::new(profile.clone());
        &historical
    };
    let accounts = economy.accounts(&economy.policy);
    let relation=r.game.nation.as_ref().and_then(|n|n.relations.iter().find(|c|c.code==code));
    let gdp=relation.map(|c|c.gdp).unwrap_or(economy.gdp());
    let debt=relation.map(|c|c.debt).unwrap_or(economy.debt);
    let population=if live{r.game.nation.as_ref().map(|n|n.demography.population).unwrap_or(economy.profile.population)}else{relation.map(|c|c.population).unwrap_or(economy.profile.population)};
    let revenue=relation.map(|c|c.gdp*c.revenue_ratio/100.).unwrap_or(accounts.revenue);
    let spending=relation.map(|c|c.gdp*c.spending_ratio/100.).unwrap_or(accounts.spending);
    let military=r.game.nation.as_ref().map(|n|{
        let groups:Vec<_>=n.operations.groups.iter().filter(|g|g.country==code&&g.status!="destroyed").collect();let personnel=groups.iter().map(|g|g.personnel).sum::<f64>();
        let branches:Vec<_>=["infantry","armor","air","navy","missile","anti_missile"]
            .iter()
            .map(|branch|json!({
                "branch":branch,
                "personnel":groups.iter().filter(|g|g.branch==*branch).map(|g|g.personnel).sum::<f64>(),
                "equipment":groups.iter().filter(|g|g.branch==*branch).map(|g|g.equipment).sum::<f64>()
            }))
            .collect();
        json!({
            "personnel":personnel,
            "population_share":personnel/population.max(1.)*100.,
            "reserves":if live{Some(n.military.reserves)}else{None},
            "bases":n.operations.bases.iter().filter(|b|b.country==code&&b.health>0.).count(),
            "missiles":n.operations.arsenals.iter().find(|a|a.country==code).map(|a|a.missiles).unwrap_or(0),
            "interceptors":n.operations.arsenals.iter().find(|a|a.country==code).map(|a|a.interceptors).unwrap_or(0),
            "branches":branches
        })
    });
    Ok(Json(json!({
        "country":country,
        "leader":head_of_state(country,if live{r.game.nation.as_ref()}else{None}),
        "military":military,
        "kind":if live {"simulation"} else if relation.is_some(){"world_simulation"}else {"historical_reference"},
        "date":if live||relation.is_some() {Some(r.game.date())} else {None},
        "relation":relation,
        "stats":{
            "currency":economy.profile.currency,
            "gdp":gdp,
            "debt":debt,
            "debt_ratio":debt/gdp*100.0,
            "growth":relation.map(|c|c.growth).unwrap_or(economy.growth),
            "inflation":relation.map(|c|c.inflation).unwrap_or(economy.inflation),
            "unemployment":relation.map(|c|c.unemployment).unwrap_or(economy.unemployment),
            "population":population,
            "revenue":revenue,
            "spending":spending,
            "balance":revenue-spending,
            "balance_ratio":(revenue-spending)/gdp*100.0,
            "interest":relation.map(|c|c.gdp*c.interest_ratio/100.).unwrap_or(accounts.interest)
        },
        "sources":economy.profile.sources,
        "assumptions":economy.profile.assumptions
    })))
}
#[derive(Deserialize)]
struct NewGame {
    country: String,
}
async fn new_game(State(state): State<AppState>, Json(request): Json<NewGame>) -> ApiResult {
    let country = state
        .countries
        .iter()
        .find(|c| c.code == request.country)
        .cloned()
        .ok_or_else(|| {
            error(
                StatusCode::BAD_REQUEST,
                "Ce pays n’est pas disponible dans ce scénario.",
            )
        })?;
    let mut runtime = state.runtime.lock().unwrap();
    let profile = state
        .profiles
        .iter()
        .find(|p| p.code == country.code)
        .cloned()
        .ok_or_else(|| error(StatusCode::CONFLICT, "Profil économique indisponible."))?;
    let mut economy=Economy::new(profile);
    let mut nation=Nation::new(&country,&economy,&state.countries,&state.profiles,0);
    nation.initialize_world(&state.regions,0);
    nation.initialize_operations(&economy,&state.regions,&state.cities,0);
    nation.update_impact(&mut economy,0);
    nation.refresh_systems(&mut economy,0,0.);
    nation.update_impact(&mut economy,0);
    nation.refresh_presidency(&economy,0,0.);
    runtime.game = Game {
        country: Some(country),
        economy: Some(economy),
        nation: Some(nation),
        revision: runtime.game.revision + 1,
        ..Game::default()
    };
    runtime.clock.reset();
    runtime.last_tick = Instant::now();
    runtime.last_client = Instant::now();
    runtime.idle_paused = false;
    persist(&state, &mut runtime);
    Ok(snapshot(&runtime))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PolicyRequest {
    policy: Policy,
    expected_version: u64,
}
async fn economic_policy(
    State(state): State<AppState>,
    Json(request): Json<PolicyRequest>,
) -> ApiResult {
    request
        .policy
        .validate()
        .map_err(|m| error(StatusCode::BAD_REQUEST, m))?;
    let mut r = state.runtime.lock().unwrap();
    let hour = r.game.elapsed_hours;
    let Game {economy,nation,..}=&mut r.game;
    let economy = economy
        .as_mut()
        .ok_or_else(|| error(StatusCode::CONFLICT, "Choisissez d’abord un pays."))?;
    if request.expected_version != economy.policy_version {
        return Err(error(
            StatusCode::CONFLICT,
            "Le budget a changé dans une autre fenêtre. Rechargez le projet de loi.",
        ));
    }
    nation.as_mut().ok_or_else(||error(StatusCode::CONFLICT,"Institutions indisponibles."))?
        .submit_bill(request.policy, economy, hour)
        .map_err(|m| error(StatusCode::BAD_REQUEST, m))?;
    r.game.revision += 1;
    r.last_client = Instant::now();
    r.saved=false;
    Ok(snapshot(&r))
}
#[derive(Deserialize)]
struct DealRequest{target:String,#[serde(default)]give:Vec<diplomacy::Term>,#[serde(default)]ask:Vec<diplomacy::Term>}
// Estimation sans effet : le joueur voit la réaction probable avant d’envoyer sa proposition.
async fn deal_preview(State(state):State<AppState>,Json(request):Json<DealRequest>)->ApiResult {
    let r=state.runtime.lock().unwrap();
    let hour=r.game.elapsed_hours;
    let country=r.game.country.as_ref().ok_or_else(||error(StatusCode::CONFLICT,"Choisissez d’abord un pays."))?;
    let economy=r.game.economy.as_ref().ok_or_else(||error(StatusCode::CONFLICT,"Économie indisponible."))?;
    let nation=r.game.nation.as_ref().ok_or_else(||error(StatusCode::CONFLICT,"Institutions indisponibles."))?;
    let preview=nation.evaluate_deal(economy,&country.code,&request.target,&request.give,&request.ask,hour).map_err(|m|error(StatusCode::BAD_REQUEST,m))?;
    Ok(Json(json!(preview)))
}
async fn national_action(State(state):State<AppState>,Json(action):Json<Action>)->Result<Response,(StatusCode,Json<Value>)> {
    let mut r=state.runtime.lock().unwrap();
    let hour=r.game.elapsed_hours;
    let Game {country,economy,nation,..}=&mut r.game;
    let country=country.as_ref().ok_or_else(||error(StatusCode::CONFLICT,"Choisissez d’abord un pays."))?;
    let economy=economy.as_mut().ok_or_else(||error(StatusCode::CONFLICT,"Économie indisponible."))?;
    nation.as_mut().ok_or_else(||error(StatusCode::CONFLICT,"Institutions indisponibles."))?
        .act(action,economy,country,&state.regions,hour).map_err(|m|error(StatusCode::BAD_REQUEST,m))?;
    r.game.revision+=1;r.last_client=Instant::now();r.saved=false;
    let tag=snapshot_tag(&r);let view=snapshot(&r).0;drop(r);
    let body=Bytes::from(serde_json::to_vec(&view).expect("JSON snapshot serialization"));
    state.runtime.lock().unwrap().snapshot_cache=Some((tag.clone(),body.clone()));
    Ok(([("content-type","application/json".to_owned()),("etag",tag)],body).into_response())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PreviewRequest {
    policy: Policy,
}
async fn economic_preview(
    State(state): State<AppState>,
    Json(request): Json<PreviewRequest>,
) -> ApiResult {
    request
        .policy
        .validate()
        .map_err(|m| error(StatusCode::BAD_REQUEST, m))?;
    let r = state.runtime.lock().unwrap();
    let economy = r
        .game
        .economy
        .as_ref()
        .ok_or_else(|| error(StatusCode::CONFLICT, "Choisissez d’abord un pays."))?;
    Ok(Json(economy.preview(&request.policy)))
}
#[derive(Deserialize)]
struct Control {
    action: String,
    speed: Option<u32>,
}
async fn control(State(state): State<AppState>, Json(request): Json<Control>) -> ApiResult {
    let wait=["pause","save"].contains(&request.action.as_str());
    let result=control_change(&state,request)?;
    if wait{wait_for_save(&state,result.0["revision"].as_u64().unwrap_or(0)).await?;return Ok(snapshot(&state.runtime.lock().unwrap()));}
    Ok(result)
}
fn control_change(state:&AppState,request:Control)->ApiResult{
    let save_now=["pause","save"].contains(&request.action.as_str());
    let mut runtime = state.runtime.lock().unwrap();
    if runtime.game.country.is_none() {
        return Err(error(StatusCode::CONFLICT, "Choisissez d’abord un pays."));
    }
    if runtime.game.nation.as_ref().is_some_and(|n|n.institutions.ended())&&["resume","step"].contains(&request.action.as_str()) {
        return Err(error(StatusCode::CONFLICT,"Le président a été destitué. Commencez une nouvelle partie depuis le menu."));
    }
    match request.action.as_str() {
        "pause" => runtime.game.running = false,
        "resume" => runtime.game.running = true,
        "speed" => {
            let speed = request
                .speed
                .filter(|s| SPEEDS.contains(s))
                .ok_or_else(|| error(StatusCode::BAD_REQUEST, "Vitesse invalide."))?;
            runtime.game.speed = speed;
        }
        "step" => {
            if runtime.game.running {
                return Err(error(
                    StatusCode::CONFLICT,
                    "Mettez la partie en pause pour avancer d’une heure.",
                ));
            }
            runtime.game.advance(1);
        }
        "save" => {},
        _ => return Err(error(StatusCode::BAD_REQUEST, "Commande inconnue.")),
    }
    runtime.game.revision += 1;
    runtime.clock.reset();
    runtime.last_tick = Instant::now();
    runtime.last_client = Instant::now();
    runtime.idle_paused = false;
    runtime.saved=false;
    if save_now{persist(state, &mut runtime);}
    Ok(snapshot(&runtime))
}
#[tokio::main]
async fn main() {
    let catalog_path = std::env::var("GAMEGPT_COUNTRIES").unwrap_or_else(|_| {
        format!(
            "{}/../public/data/playable-countries.json",
            env!("CARGO_MANIFEST_DIR")
        )
    });
    let countries: Vec<Country> = serde_json::from_slice(
        &fs::read(catalog_path).expect("missing playable countries catalog"),
    )
    .expect("invalid countries catalog");
    let profile_path = std::env::var("GAMEGPT_ECONOMY").unwrap_or_else(|_| {
        format!(
            "{}/../public/data/economy-profiles.json",
            env!("CARGO_MANIFEST_DIR")
        )
    });
    let profiles: Vec<Profile> =
        serde_json::from_slice(&fs::read(profile_path).expect("missing economy profiles"))
            .expect("invalid economy profiles");
    let regions_path=std::env::var("GAMEGPT_REGIONS").unwrap_or_else(|_|format!("{}/../public/data/regions.geojson",env!("CARGO_MANIFEST_DIR")));
    let catalog:RegionCatalog=serde_json::from_slice(&fs::read(regions_path).expect("missing regions catalog")).expect("invalid regions catalog");
    let regions:Vec<Region>=catalog.features.into_iter().map(|f|{let mut r=f.properties;r.center=f.geometry.as_ref().and_then(operations::center);r.geometry=f.geometry;r}).collect();
    let cities_path=std::env::var("GAMEGPT_CITIES").unwrap_or_else(|_|format!("{}/../public/data/cities.geojson",env!("CARGO_MANIFEST_DIR")));
    let cities:Arc<Value>=Arc::new(serde_json::from_slice(&fs::read(cities_path).expect("missing cities catalog")).expect("invalid cities catalog"));
    let save_path = PathBuf::from(
        std::env::var("GAMEGPT_SAVE")
            .unwrap_or_else(|_| format!("{}/../.game/save.json", env!("CARGO_MANIFEST_DIR"))),
    );
    let aliases_path=std::env::var("GAMEGPT_REGION_ALIASES").unwrap_or_else(|_|format!("{}/../public/data/region-aliases.json",env!("CARGO_MANIFEST_DIR")));
    let region_aliases=provinces::load(std::path::Path::new(&aliases_path));
    let mut game = Game::default();
    let mut warning = None;
    let mut migrated = false;
    if save_path.exists() {
        // Les sauvegardes antérieures aux provinces simplifiées sont converties ici.
        let mut provinces_migrated=false;
        match fs::read(&save_path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .and_then(|mut v| {provinces_migrated=provinces::remap(&mut v,&region_aliases);serde_json::from_value::<Game>(v).ok()})
        {
            Some(mut restored)
                if [1, 2, 3].contains(&restored.schema_version)
                    && restored.elapsed_hours < 50_000_000
                    && SPEEDS.contains(&restored.speed)
                    && restored
                        .country
                        .as_ref()
                        .is_none_or(|c| countries.iter().any(|p| p.code == c.code))
                    && restored.nation.as_ref().is_none_or(Nation::valid)
                    && restored.economy.as_ref().is_none_or(|e| {
                        e.valid()
                            && restored
                                .country
                                .as_ref()
                                .is_some_and(|c| c.code == e.profile.code)
                    }) =>
            {
                restored.running = false;
                if provinces_migrated {
                    let backup=save_path.with_extension("before-provinces.backup.json");
                    if !backup.exists(){fs::copy(&save_path,&backup).expect("cannot back up save before province migration");}
                    if let Some(nation)=restored.nation.as_mut(){
                        for control in &mut nation.controls{if let Some(region)=regions.iter().find(|r|r.id==control.region_id){control.name=region.label();}}
                    }
                    migrated=true;
                }
                if restored.schema_version == 1
                    || (restored.country.is_some() && restored.economy.is_none())
                {
                    let backup = save_path.with_extension("v1.backup.json");
                    if !backup.exists() {
                        fs::copy(&save_path, &backup).expect("cannot back up legacy save");
                    }
                    if let Some(country) = restored.country.as_ref() {
                        let profile = profiles
                            .iter()
                            .find(|p| p.code == country.code)
                            .expect("missing migration profile")
                            .clone();
                        let mut e = Economy::new(profile);
                        e.history.clear();
                        e.record(restored.elapsed_hours);
                        e.ledger.year = chrono::DateTime::parse_from_rfc3339(&restored.date())
                            .unwrap()
                            .year();
                        e.decisions.push(economy::Decision {hour:restored.elapsed_hours,effective_hour:restored.elapsed_hours,description:"Initialisation du modèle économique sur la partie existante ; heures passées non recalculées.".into()});
                        restored.economy = Some(e);
                    }
                    restored.schema_version = 2;
                    migrated = true;
                }
                if restored.nation.is_none() {
                    if let (Some(country),Some(economy))=(restored.country.as_ref(),restored.economy.as_ref()) {
                        let backup=save_path.with_extension("before-nation.backup.json");
                        if !backup.exists(){fs::copy(&save_path,&backup).expect("cannot back up save before nation migration");}
                        restored.nation=Some(Nation::new(country,economy,&countries,&profiles,restored.elapsed_hours));
                        migrated=true;
                    }
                }
                if restored.schema_version!=3 {restored.schema_version=3;migrated=true;}
                if let (Some(nation),Some(economy))=(restored.nation.as_mut(),restored.economy.as_mut()){
                    if nation.apply_france_majority(restored.country.as_ref().map(|c|c.code.as_str()).unwrap_or(""),restored.elapsed_hours){migrated=true;}
                    if !nation.world.initialized{nation.initialize_world(&regions,restored.elapsed_hours);migrated=true;}
                    if !nation.operations.initialized{migrated=true;}if nation.initialize_operations(economy,&regions,&cities,restored.elapsed_hours){migrated=true;}
                    if !nation.development.initialized||!nation.presidency.initialized||!nation.europe.initialized {migrated=true;}
                    if !nation.grid.initialized||!nation.institutions.initialized||!nation.military.initialized {migrated=true;}
                    nation.refresh_systems(economy,restored.elapsed_hours,0.);
                    nation.update_impact(economy,restored.elapsed_hours);
                    nation.refresh_presidency(economy,restored.elapsed_hours,0.);
                }
                game = restored;
            }
            _ => {
                warning = Some("La sauvegarde n’a pas pu être chargée ; le fichier original est conservé en save.corrupt.".into());
                let _ = fs::rename(&save_path, save_path.with_extension("corrupt"));
            }
        }
    }
    let now = Instant::now();
    let restored = game.country.is_some();
    let last_saved_hour=if restored{Some(game.elapsed_hours)}else{None};
    let state = AppState {
        runtime: Arc::new(Mutex::new(Runtime {
            engine_id: chrono::Utc::now().timestamp_micros().to_string(),
            game,
            clock: Clock::default(),
            last_tick: now,
            last_client: now,
            last_save: now,
            saved: restored,
            persistence_error: warning,
            idle_paused: false,
            snapshot_cache: None,
            save_requested: false,
            saving: false,
            last_saved_revision: 0,
            completed_save_revision: 0,
            last_saved_hour,
        })),
        countries: Arc::new(countries),
        profiles: Arc::new(profiles),
        regions: Arc::new(regions),
        cities: cities.clone(),
        save_path,
    };
    start_save_worker(state.clone());
    if migrated {
        persist(&state, &mut state.runtime.lock().unwrap());
    }
    let clock_state = state.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(100));
            let mut r = clock_state.runtime.lock().unwrap();
            let now = Instant::now();
            let elapsed = now.duration_since(r.last_tick);
            r.last_tick = now;
            if r.game.running && now.duration_since(r.last_client) > Duration::from_secs(15) {
                r.game.running = false;
                r.game.revision += 1;
                r.idle_paused = true;
                r.clock.reset();
                persist(&clock_state, &mut r);
            }
            let Runtime { game, clock, .. } = &mut *r;
            let due=clock.due_hours(game,elapsed.min(Duration::from_secs(2)));
            let expected_revision=r.game.revision;drop(r);
            // Release the shared state between simulated hours so commands can run.
            for step in 0..due{
                let mut hour_runtime=clock_state.runtime.lock().unwrap();
                if !hour_runtime.game.running||hour_runtime.game.revision!=expected_revision+step{break;}
                hour_runtime.game.advance(1);hour_runtime.saved=false;drop(hour_runtime);
                std::thread::yield_now();
            }
            let mut r=clock_state.runtime.lock().unwrap();
            if r.game.country.is_some()
                && !r.saved
                && !r.saving && !r.save_requested
                && r.last_saved_hour.is_none_or(|h|r.game.elapsed_hours<h||r.game.elapsed_hours.saturating_sub(h)>=336)
                // En vitesse ×168, 336 heures passent en 2 s : au plus une sauvegarde automatique
                // toutes les 30 s. Pause, sauvegarde manuelle et mise en veille enregistrent tout de suite.
                && (r.last_saved_hour.is_none()||Instant::now().duration_since(r.last_save)>=AUTOSAVE_INTERVAL)
                && (r.persistence_error.is_none()||Instant::now().duration_since(r.last_save)>=Duration::from_secs(30))
            {
                persist(&clock_state, &mut r);
            }
        }
    });
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/game", get(get_game))
        .route("/api/countries/{code}", get(country_report))
        .route("/api/game/new", post(new_game))
        .route("/api/game/control", post(control))
        .route("/api/economy/policy", post(economic_policy))
        .route("/api/economy/preview", post(economic_preview))
        .route("/api/nation/action",post(national_action))
        .route("/api/nation/deal-preview",post(deal_preview))
        .with_state(state);
    let address = std::env::var("GAMEGPT_BIND").unwrap_or_else(|_| "127.0.0.1:8081".into());
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("cannot bind engine address");
    println!("GameGPT engine listening on {address}");
    axum::serve(listener, app)
        .await
        .expect("engine server failed");
}



