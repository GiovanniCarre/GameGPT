use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const MODEL_VERSION: u32 = 1;
pub const MINISTRIES: [&str; 8] = [
    "Solidarités et retraites",
    "Santé",
    "Éducation",
    "Défense",
    "Intérieur et sécurité",
    "Justice",
    "Transports et infrastructures",
    "Recherche et industrie",
];
const SHARES: [f64; 8] = [0.445, 0.205, 0.12, 0.04, 0.035, 0.02, 0.085, 0.05];
pub const PROGRAM_NAMES: [[&str; 3]; 8] = [
    ["Retraites", "Allocations et solidarité", "Accompagnement vers l’emploi"],
    ["Hôpitaux", "Soins de proximité", "Prévention"],
    ["Écoles primaires", "Enseignement secondaire", "Enseignement supérieur"],
    ["Forces terrestres", "Forces navales", "Forces aériennes"],
    ["Police de terrain", "Enquêtes et renseignement", "Secours et protection civile"],
    ["Tribunaux", "Administration pénitentiaire", "Accès au droit"],
    ["Routes et ouvrages", "Réseau ferroviaire", "Ports et aéroports"],
    ["Recherche publique", "Innovation industrielle", "Formation et transfert technologique"],
];
pub fn default_sector_allocations() -> [[f64; 3]; 8] {
    [
        [65., 25., 10.], [60., 20., 20.], [35., 35., 30.],
        [50., 25., 25.], [55., 30., 15.], [45., 40., 15.],
        [45., 35., 20.], [45., 35., 20.],
    ]
}
fn program_delay(sector: usize, program: usize) -> f64 {
    match sector {
        2 => [2., 3., 3.5][program],
        3 => [0.75, 1.5, 1.0][program],
        4 => [0.5, 0.75, 0.35][program],
        7 => [3., 2., 1.5][program],
        _ => 0.5,
    }
}
const TAX_WEIGHTS: [f64; 7] = [0.14, 0.065, 0.05, 0.355, 0.05, 0.175, 0.165];
pub const TAX_LABELS: [&str; 7] = [
    "TVA",
    "Impôt sur le revenu",
    "Impôt sur les sociétés",
    "Cotisations sociales",
    "Fiscalité immobilière",
    "Autres impôts et taxes",
    "Recettes non fiscales",
];

#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub code: String,
    pub currency: String,
    pub gdp_million: f64,
    pub population: f64,
    pub growth: f64,
    pub inflation: f64,
    pub deflator: f64,
    pub unemployment: f64,
    pub debt_ratio: f64,
    pub revenue_ratio: f64,
    pub spending_ratio: f64,
    pub interest_ratio: f64,
    pub sources: Vec<Value>,
    pub assumptions: Vec<String>,
    pub imported_at: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CustomTax {
    pub id: String,
    pub name: String,
    pub base: String,
    pub rate: f64,
}
impl CustomTax {
    pub fn base_share(&self) -> f64 {
        // Stylised tax bases relative to annual GDP; property is an asset stock.
        match self.base.as_str() {
            "consumption" => 0.55,
            "income" => 0.50,
            "profits" => 0.18,
            "property" => 2.8,
            "gdp" => 1.0,
            _ => 0.0,
        }
    }
    pub fn max_rate(&self) -> f64 {
        if self.base == "property" { 5.0 } else { 30.0 }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub vat: f64,
    pub vat_reduced: f64,
    pub corporate: f64,
    pub payroll: f64,
    pub property: f64,
    pub income_rates: [f64; 5],
    pub ministry_multipliers: [f64; 8],
    pub index_budgets: bool,
    #[serde(default)]
    pub custom_taxes: Vec<CustomTax>,
    #[serde(default = "default_sector_allocations")]
    pub sector_allocations: [[f64; 3]; 8],
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            vat: 20.,
            vat_reduced: 5.5,
            corporate: 25.,
            payroll: 40.,
            property: 0.7,
            income_rates: [0., 11., 30., 41., 45.],
            ministry_multipliers: [1.; 8],
            index_budgets: true,
            custom_taxes: Vec::new(),
            sector_allocations: default_sector_allocations(),
        }
    }
}
impl Policy {
    pub fn validate(&self) -> Result<(), &'static str> {
        for allocation in &self.sector_allocations {
            if allocation.iter().any(|n| !n.is_finite() || *n < 5.0 || *n > 90.0)
                || (allocation.iter().sum::<f64>() - 100.0).abs() > 1e-6
            {
                return Err("Chaque secteur doit répartir 100 % de son budget entre trois priorités, chacune entre 5 et 90 %.");
            }
        }
        if self.custom_taxes.len() > 12 {
            return Err("Le modèle accepte au maximum douze taxes personnalisées.");
        }
        let mut ids = std::collections::HashSet::new();
        let mut additional_load = 0.0;
        for tax in &self.custom_taxes {
            if tax.id.is_empty() || tax.id.len() > 64
                || !tax.id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
                || !ids.insert(&tax.id)
            {
                return Err("Chaque taxe doit avoir un identifiant unique valide.");
            }
            if tax.name.trim().is_empty() || tax.name.chars().count() > 60
                || tax.name.chars().any(char::is_control)
            {
                return Err("Le nom d’une taxe doit contenir entre un et soixante caractères.");
            }
            if tax.base_share() == 0.0 || !tax.rate.is_finite()
                || tax.rate < 0.0 || tax.rate > tax.max_rate()
            {
                return Err("L’assiette ou le taux d’une taxe personnalisée est invalide.");
            }
            additional_load += tax.base_share() * tax.rate;
        }
        if additional_load > 20.0 + 1e-9 {
            return Err("Les taxes supplémentaires ne peuvent dépasser 20 % du PIB avant réactions économiques.");
        }
        for (n, max) in [
            (self.vat, 40.),
            (self.vat_reduced, 30.),
            (self.corporate, 60.),
            (self.payroll, 70.),
            (self.property, 5.),
        ] {
            if !n.is_finite() || n < 0. || n > max {
                return Err("Un taux fiscal est hors des limites du modèle.");
            }
        }
        if self.vat_reduced > self.vat {
            return Err("La TVA réduite doit rester inférieure ou égale au taux normal.");
        }
        if self
            .income_rates
            .iter()
            .any(|n| !n.is_finite() || *n < 0. || *n > 65.)
            || self.income_rates.windows(2).any(|w| w[0] > w[1])
        {
            return Err("Les taux des tranches doivent être croissants, entre 0 et 65 %.");
        }
        if self
            .ministry_multipliers
            .iter()
            .any(|n| !n.is_finite() || *n < 0.25 || *n > 3.)
        {
            return Err(
                "Les enveloppes ministérielles doivent rester entre 25 et 300 % du budget initial.",
            );
        }
        Ok(())
    }
}
pub fn progressive_tax(income: f64, thresholds: &[f64; 4], rates: &[f64; 5]) -> f64 {
    let mut total = 0.;
    let mut lower = 0.;
    for i in 0..5 {
        let upper = if i < 4 { thresholds[i] } else { income };
        total += (income.min(upper) - lower).max(0.) * rates[i] / 100.;
        lower = upper;
    }
    total
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Point {
    pub hour: u64,
    pub gdp: f64,
    pub real_gdp: f64,
    pub debt: f64,
    pub growth: f64,
    pub inflation: f64,
    pub deficit: f64,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Ledger {
    pub year: i32,
    pub receipts: f64,
    pub spending: f64,
    pub interest: f64,
    pub opening_debt: f64,
    pub opening_cash: f64,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Decision {
    pub hour: u64,
    pub effective_hour: u64,
    pub description: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Pending {
    pub effective_hour: u64,
    pub policy: Policy,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Economy {
    pub model_version: u32,
    pub profile: Profile,
    pub policy: Policy,
    pub policy_version: u64,
    pub pending: Option<Pending>,
    pub real_gdp: f64,
    pub price_index: f64,
    pub consumer_index: f64,
    pub growth: f64,
    pub inflation: f64,
    pub unemployment: f64,
    pub debt: f64,
    pub cash: f64,
    pub coupon: f64,
    #[serde(default)] pub arrears: f64,
    #[serde(default)] pub credit_blocked: bool,
    #[serde(default)] pub credit_premium: f64,
    pub output_gap: f64,
    pub price_shock: f64,
    pub services: [f64; 8],
    // Old saves inherit each sector's previous capacity across its three programs.
    #[serde(default)]
    pub program_services: Option<[[f64; 3]; 8]>,
    pub ledger: Ledger,
    pub completed_years: Vec<Ledger>,
    pub history: Vec<Point>,
    pub decisions: Vec<Decision>,
    #[serde(default)] pub scenario_spending: f64,
    #[serde(default)] pub scenario_revenue: f64,#[serde(default)] pub territorial_disruption:f64,
    #[serde(default)] pub scenario_tax_relief: f64,
    #[serde(default)] pub scenario_payroll_relief: f64,
    #[serde(default)] pub scenario_growth: f64,
    #[serde(default)] pub scenario_inflation: f64,
    /// Dépenses publiques normales des territoires annexés : elles font partie de la référence
    /// de la surchauffe et ne sont donc pas comptées comme une relance inflationniste.
    #[serde(default)] pub annexed_reference: f64,
    #[serde(default)] pub bond_debt: f64,
    #[serde(default)] pub bond_interest: f64,
    /// Niveau de dépenses auquel l'économie s'est habituée, en part de la référence complète
    /// (ministères à 100 % et services des territoires annexés). 0 : pas encore initialisé (1).
    #[serde(default)] pub spending_norm: f64,
    /// Pression fiscale (% du PIB) à laquelle l'économie s'est habituée. 0 : pas encore initialisée.
    #[serde(default)] pub revenue_norm: f64,
}
#[derive(Clone, Serialize)]
pub struct TaxRevenue {
    pub id: String,
    pub name: String,
    pub base: String,
    pub rate: f64,
    pub base_amount: f64,
    pub receipt: f64,
}
#[derive(Clone, Serialize)]
pub struct Accounts {
    pub revenues: [f64; 7],
    pub ministries: [f64; 8],
    pub revenue: f64,
    pub primary: f64,
    pub interest: f64,
    pub spending: f64,
    pub balance: f64,
    pub primary_balance: f64,
    pub custom_revenues: Vec<TaxRevenue>,
    pub custom_revenue_total: f64,
    pub scenario_spending: f64,
    pub scenario_revenue: f64,
}
impl Economy {
    pub fn new(profile: Profile) -> Self {
        let gdp = profile.gdp_million;
        let debt = gdp * profile.debt_ratio / 100.;
        let coupon = if debt > 0. {
            gdp * profile.interest_ratio / 100. / debt * 100.
        } else {
            0.
        };
        let mut e = Self {
            model_version: MODEL_VERSION,
            real_gdp: gdp,
            price_index: 1.,
            consumer_index: 1.,
            growth: profile.growth,
            inflation: profile.inflation,
            unemployment: profile.unemployment,
            debt,
            cash: 0.,
            coupon,
            arrears:0.,credit_blocked:false,credit_premium:0.,
            profile,
            policy: Policy::default(),
            policy_version: 0,
            pending: None,
            output_gap: 0.,
            price_shock: 0.,
            services: [100.; 8],
            program_services: Some([[100.; 3]; 8]),
            ledger: Ledger {
                year: 2026,
                opening_debt: debt,
                ..Ledger::default()
            },
            completed_years: vec![],
            history: vec![],
            decisions: vec![],
            scenario_spending: 0., scenario_revenue:0.,territorial_disruption:0., scenario_tax_relief:0., scenario_payroll_relief:0., scenario_growth: 0., scenario_inflation: 0., annexed_reference: 0.,
            bond_debt:0.,bond_interest:0.,spending_norm:1.,revenue_norm:0.,
        };
        e.record(0);
        e
    }
    pub fn gdp(&self) -> f64 {
        self.real_gdp * self.price_index
    }
    /// Niveau moyen des ministères (1 = budget de référence), pondéré par leur poids dans les dépenses.
    /// Les dépenses publiques des territoires annexés suivent ce niveau.
    pub fn ministry_level(&self) -> f64 {
        SHARES.iter().zip(self.policy.ministry_multipliers.iter()).map(|(s, m)| s * m).sum::<f64>() / SHARES.iter().sum::<f64>()
    }
    pub fn baseline_primary(&self) -> f64 {
        self.profile.gdp_million
            * (self.profile.spending_ratio - self.profile.interest_ratio).max(0.)
            / 100.
    }
    pub fn thresholds(&self) -> [f64; 4] {
        if self.profile.code == "FRA" {
            [11497., 29315., 83823., 180294.]
        } else {
            let per_cap = self.profile.gdp_million * 1e6 / self.profile.population.max(1.);
            [per_cap * 0.28, per_cap * 0.72, per_cap * 2., per_cap * 4.4]
        }
    }
    fn income_yield(&self, policy: &Policy) -> f64 {
        let t = self.thresholds();
        let incomes = [
            t[0] * 0.7,
            t[0] * 1.5,
            t[1] * 1.1,
            t[1] * 1.8,
            t[2] * 1.2,
            t[3] * 1.4,
        ];
        let weights = [0.3, 0.25, 0.23, 0.12, 0.08, 0.02];
        incomes
            .iter()
            .zip(weights)
            .map(|(i, w)| progressive_tax(*i, &t, &policy.income_rates) * w)
            .sum()
    }
    pub fn accounts(&self, p: &Policy) -> Accounts {
        let base = Policy::default();
        let employment = ((100. - self.unemployment) / (100. - self.profile.unemployment).max(1.))
            .clamp(0.3, 1.4);
        let response = |rate: f64, reference: f64, elasticity: f64| {
            rate / reference * (-elasticity * (rate - reference) / 100.).exp()
        };
        let vat = (p.vat * 0.8 + p.vat_reduced * 0.2) / (base.vat * 0.8 + base.vat_reduced * 0.2);
        let income = self.income_yield(p) / self.income_yield(&base).max(0.001);
        let factors = [
            vat * (-0.5 * (p.vat - base.vat) / 100.).exp(),
            income * (-0.25 * (p.income_rates[4] - base.income_rates[4]) / 100.).exp() * employment,
            response(p.corporate, base.corporate, 1.2),
            response(p.payroll, base.payroll, 0.6) * employment,
            response(p.property, base.property, 1.),
            1.,
            1.,
        ];
        let mut revenues: [f64;7] = std::array::from_fn(|i| {
            self.gdp() * self.profile.revenue_ratio / 100. * TAX_WEIGHTS[i] * factors[i] * (1.-self.territorial_disruption).clamp(0.,1.)
        });
        revenues[2]=(revenues[2]-self.scenario_tax_relief).max(0.);
        revenues[3]=(revenues[3]-self.scenario_payroll_relief).max(0.);
        let index = if p.index_budgets {
            self.consumer_index
        } else {
            1.
        };
        let ministries = std::array::from_fn(|i| {
            self.baseline_primary() * SHARES[i] * p.ministry_multipliers[i] * index
        });
        let custom_revenues: Vec<TaxRevenue> = p.custom_taxes.iter().map(|tax| {
            let employment_factor = if tax.base == "income" { employment } else { 1.0 };
            let base_amount = self.gdp() * tax.base_share() * employment_factor * (1.-self.territorial_disruption).clamp(0.,1.);
            let elasticity = if tax.base == "profits" { 1.2 } else { 0.6 };
            let receipt = base_amount * tax.rate / 100.0 * (-elasticity * tax.rate / 100.0).exp();
            TaxRevenue { id: tax.id.clone(), name: tax.name.trim().into(), base: tax.base.clone(), rate: tax.rate, base_amount, receipt }
        }).collect();
        let custom_revenue_total: f64 = custom_revenues.iter().map(|t| t.receipt).sum();
        let revenue = revenues.iter().sum::<f64>() + custom_revenue_total+self.scenario_revenue;
        let mut primary = ministries.iter().sum::<f64>();
        // Automatic stabiliser: additional unemployment benefits, separated from chosen envelopes.
        primary += self.gdp() * 0.002 * (self.unemployment - self.profile.unemployment).max(0.);
        primary += self.scenario_spending;
        let interest = (self.debt-self.bond_debt).max(0.) * self.coupon / 100. + self.bond_interest;
        let spending = primary + interest;
        Accounts {
            revenues,
            ministries,
            revenue,
            primary,
            interest,
            spending,
            balance: revenue - spending,
            primary_balance: revenue - primary,
            custom_revenues,
            custom_revenue_total,
            scenario_spending: self.scenario_spending,
            scenario_revenue:self.scenario_revenue,
        }
    }
    pub fn borrowing_rate(&self) -> f64 {
        // Market yield is not a player-controlled central-bank policy rate.
        let base = if self.profile.currency == "EUR" {
            3.2
        } else {
            (self.profile.inflation + 2.).clamp(2., 25.)
        };
        let debt_delta = self.debt / self.gdp() * 100. - self.profile.debt_ratio;
        (base + 0.025 * debt_delta.max(0.) + 0.4 * (self.inflation - self.profile.inflation)+self.credit_premium)
            .clamp(0.1, 40.)
    }
    // Positive transfers are public expenditure, negative transfers are disposal receipts.
    // Borrowing never counts as revenue. Preserve debt - cash = cumulative deficits.
    pub fn transfer(&mut self, amount: f64) {
        if amount >= 0. {
            self.ledger.spending += amount;
            let used=self.cash.min(amount);self.cash-=used;if self.credit_blocked{self.arrears+=amount-used;}else{self.debt+=amount-used;}
        } else {
            self.ledger.receipts -= amount;
            let settled=self.arrears.min(-amount);self.arrears-=settled;let receipt=-amount-settled;let paid=(self.debt-self.bond_debt).max(0.).min(receipt);self.debt-=paid;self.cash+=receipt-paid;
        }
    }
    pub fn queue(&mut self, policy: Policy, hour: u64) -> Result<(), &'static str> {
        policy.validate()?;
        let effective_hour = (hour / 24 + 1) * 24;
        self.pending = Some(Pending {
            effective_hour,
            policy,
        });
        self.policy_version += 1;
        self.decisions.push(Decision {
            hour,
            effective_hour,
            description: "Loi fiscale et budget votés · application au prochain minuit".into(),
        });
        if self.decisions.len() > 30 {
            self.decisions.remove(0);
        }
        Ok(())
    }
    pub fn tick(&mut self, hour: u64, hours_in_year: f64) {
        let dt = 1. / hours_in_year;
        let a = self.accounts(&self.policy);
        self.ledger.receipts += a.revenue * dt;
        self.ledger.spending += a.spending * dt;
        self.ledger.interest += a.interest * dt;
        let funding = -a.balance * dt;
        if funding >= 0. {
            let used = self.cash.min(funding);
            self.cash -= used;
            if self.credit_blocked{self.arrears+=funding-used;}else{self.debt+=funding-used;}
        } else {
            let settled=self.arrears.min(-funding);self.arrears-=settled;
            let repayment = (self.debt-self.bond_debt).max(0.).min(-funding-settled);
            self.debt -= repayment;
            self.cash += -funding - repayment-settled;
        }
        // Une coupe ou une hausse budgétaire est un choc, pas un régime permanent : l'économie s'habitue
        // au nouveau niveau de dépenses et d'impôts en environ deux ans, et la croissance revient à son rythme normal.
        let full_reference = self.baseline_primary() * self.consumer_index + self.annexed_reference;
        let revenue_ratio = a.revenue / self.gdp() * 100.;
        if self.spending_norm <= 0. { self.spending_norm = 1.; }
        if self.revenue_norm <= 0. { self.revenue_norm = self.profile.revenue_ratio; }
        let tax_delta = revenue_ratio - self.revenue_norm;
        let reference = full_reference * self.spending_norm;
        let adapt = (dt * 1.5).min(1.);
        self.spending_norm = (self.spending_norm + (a.primary / full_reference.max(1.) - self.spending_norm) * adapt).clamp(0.2, 3.);
        self.revenue_norm = (self.revenue_norm + (revenue_ratio - self.revenue_norm) * adapt).clamp(5., 90.);
        let stimulus = ((a.primary - reference) / self.gdp() * 100. * 0.65 - tax_delta * 0.45)
            .clamp(-12., 12.);
        self.output_gap += (stimulus - self.output_gap) * dt * 3.;
        // Sortie d'austérité : dès que les dépenses remontent (ou que l'économie s'est adaptée),
        // le choc récessif cesse aussitôt au lieu de s'éteindre sur plusieurs mois.
        if self.output_gap < 0. && stimulus > self.output_gap { self.output_gap = stimulus.min(0.); }
        let productivity = (self.services[2] - 100.) * 0.008
            + (self.services[6] - 100.) * 0.012
            + (self.services[7] - 100.) * 0.015
            + (self.services[1] - 100.) * 0.002;
        let target = (self.profile.growth + self.output_gap * 0.6 + productivity + self.scenario_growth
            - 0.12
                * (self.borrowing_rate()
                    - if self.profile.currency == "EUR" {
                        3.2
                    } else {
                        (self.profile.inflation + 2.).clamp(2., 25.)
                    }))
        .clamp(-20., 40.);
        // La reprise est rapide (environ un mois), la dégradation reste progressive (environ six mois).
        self.growth += (target - self.growth) * (dt * if target > self.growth { 12. } else { 2. }).min(1.);
        self.inflation +=
            ((self.profile.inflation + 0.22 * self.output_gap + self.price_shock * 4. + self.scenario_inflation)
                .clamp(-3., 200.)
                - self.inflation)
                * dt
                * 4.;
        self.price_shock *= (-dt * 4.).exp();
        self.real_gdp *= ((1. + self.growth / 100.).max(0.01)).powf(dt);
        let deflator = (self.profile.deflator + 0.75 * (self.inflation - self.profile.inflation))
            .clamp(-5., 200.);
        self.price_index *= (1. + deflator / 100.).powf(dt);
        self.consumer_index *= (1. + self.inflation / 100.).powf(dt);
        self.unemployment = (self.unemployment
            + (-0.35 * (self.growth - self.profile.growth)
                + (self.profile.unemployment - self.unemployment) / 3.)
                * dt)
            .clamp(0.5, 45.);
        self.coupon += (self.borrowing_rate() - self.coupon) * dt / 7.;
        if self.program_services.is_none() {
            self.program_services = Some(std::array::from_fn(|i| [self.services[i]; 3]));
        }
        let reference_allocations = default_sector_allocations();
        let funding_ratio=if self.credit_blocked{(a.revenue/a.spending.max(1.)).clamp(0.15,1.)}else{1.};
        let programs = self.program_services.as_mut().unwrap();
        for i in 0..8 {
            let real_funding = self.policy.ministry_multipliers[i]
                * if self.policy.index_budgets {
                    1.
                } else {
                    1. / self.consumer_index
                };
            for j in 0..3 {
                let funding = funding_ratio * real_funding * self.policy.sector_allocations[i][j] / reference_allocations[i][j];
                let target = funding.clamp(0.15, 2.0) * 100.0;
                programs[i][j] += (target - programs[i][j]) * dt / program_delay(i, j);
            }
            self.services[i] = (0..3).map(|j| programs[i][j] * reference_allocations[i][j] / 100.0).sum();
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.effective_hour <= hour)
        {
            let pending = self.pending.take().unwrap();
            self.price_shock += 0.6
                * (0.8 * (pending.policy.vat - self.policy.vat) / (100. + self.policy.vat)
                    + 0.2 * (pending.policy.vat_reduced - self.policy.vat_reduced)
                        / (100. + self.policy.vat_reduced))
                * 100.;
            self.policy = pending.policy;
        }
    }
    pub fn start_year(&mut self, year: i32) {
        if self.ledger.year == year {
            return;
        }
        self.completed_years.push(self.ledger.clone());
        if self.completed_years.len() > 10 {
            self.completed_years.remove(0);
        }
        self.ledger = Ledger {
            year,
            opening_debt: self.debt,
            opening_cash: self.cash,
            ..Ledger::default()
        };
    }
    pub fn record(&mut self, hour: u64) {
        let a = self.accounts(&self.policy);
        self.history.push(Point {
            hour,
            gdp: self.gdp(),
            real_gdp: self.real_gdp,
            debt: self.debt,
            growth: self.growth,
            inflation: self.inflation,
            deficit: -a.balance / self.gdp() * 100.,
        });
        if self.history.len() > 121 {
            self.history.remove(0);
        }
    }
    pub fn preview(&self, policy: &Policy) -> Value {
        let a = self.accounts(policy);
        let old = self.accounts(&self.policy);
        json!({"accounts":a,"balance_change":a.balance-old.balance,"basis":"Estimation annualisée à PIB, prix et emploi actuels, après application intégrale. Les réactions futures ne sont pas incluses."})
    }
    pub fn view(&self) -> Value {
        let a = self.accounts(&self.policy);
        let warnings: Vec<&str> = [
            (self.credit_blocked,"Défaut souverain : crédit suspendu et dépenses impayées. Consultez Économie → Défaut et restructuration."),
            (
                self.debt / self.gdp() > 1.5,
                "Dette supérieure à 150 % du PIB : refinancement plus coûteux dans le modèle.",
            ),
            (
                -a.balance / self.gdp() > 0.08,
                "Déficit supérieur à 8 % du PIB : la dette augmente rapidement.",
            ),
            (
                self.inflation > 6.,
                "Inflation élevée : pouvoir d’achat et budgets non indexés sous pression.",
            ),
            (
                self.services.iter().any(|n| *n < 70.),
                "Un service public dispose de moins de 70 % de sa capacité initiale.",
            ),
        ]
        .iter()
        .filter(|(yes, _)| *yes)
        .map(|(_, text)| *text)
        .collect();
        let program_services = self.program_services.unwrap_or_else(|| std::array::from_fn(|i| [self.services[i]; 3]));
        let program_delays: [[f64; 3]; 8] = std::array::from_fn(|i| std::array::from_fn(|j| program_delay(i, j)));
        json!({"territorial_disruption":self.territorial_disruption,"available_gdp":self.gdp()*(1.-self.territorial_disruption),"arrears":self.arrears,"credit_blocked":self.credit_blocked,"credit_premium":self.credit_premium,"model_version":self.model_version,"profile":self.profile,"policy":self.policy,"policy_version":self.policy_version,"pending":self.pending,"gdp":self.gdp(),"real_gdp":self.real_gdp,"growth":self.growth,"real_growth_since_start":(self.real_gdp/self.profile.gdp_million-1.)*100.,"nominal_growth_since_start":(self.gdp()/self.profile.gdp_million-1.)*100.,"inflation":self.inflation,"unemployment":self.unemployment,"debt":self.debt,"debt_ratio":self.debt/self.gdp()*100.,"cash":self.cash,"coupon":if self.debt>0. {a.interest/self.debt*100.} else {0.},"borrowing_rate":self.borrowing_rate(),"gdp_per_capita":self.gdp()*1e6/self.profile.population.max(1.),"purchasing_power_index":self.real_gdp/self.profile.gdp_million*((100.-self.unemployment)/(100.-self.profile.unemployment).max(1.))*100.,"accounts":a,"ledger":self.ledger,"completed_years":self.completed_years,"history":self.history,"services":self.services,"program_services":program_services,"program_names":PROGRAM_NAMES,"program_delays":program_delays,"sector_reference_allocations":default_sector_allocations(),"ministries":MINISTRIES,"tax_labels":TAX_LABELS,"income_thresholds":self.thresholds(),"decisions":self.decisions,"warnings":warnings})
    }
    pub fn valid(&self) -> bool {
        self.model_version == MODEL_VERSION
            && self.program_services.as_ref().is_none_or(|programs| programs.iter().flatten().all(|n| n.is_finite() && *n >= 0.0 && *n <= 200.0))
            && self.policy.validate().is_ok()
            && self
                .pending
                .as_ref()
                .is_none_or(|p| p.policy.validate().is_ok())
            && self.profile.gdp_million > 0.
            && self.profile.population > 0.
            && [
                self.real_gdp,
                self.price_index,
                self.consumer_index,
                self.debt,
                self.cash,
                self.arrears,self.credit_premium,
                self.growth,
                self.inflation,
                self.unemployment,
                self.coupon,
                self.scenario_spending,
                self.scenario_revenue,
                self.scenario_tax_relief,
                self.scenario_payroll_relief,
                self.scenario_growth,
                self.scenario_inflation,
                self.annexed_reference,
                self.bond_debt,
                self.bond_interest,
            ]
            .iter()
            .all(|n| n.is_finite())
            && self.real_gdp > 0.
            && self.price_index > 0.
            && self.consumer_index > 0.
            && self.debt >= 0.
            && self.cash >= 0.
            && self.arrears>=0.&&self.credit_premium>=0.
            && self.scenario_spending >= 0.
            && self.annexed_reference >= 0.
            && self.scenario_tax_relief >= 0.
            && self.scenario_payroll_relief >= 0.
            && self.bond_debt >= 0. && self.bond_interest >= 0.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn france() -> Economy {
        let profiles: Vec<Profile> =
            serde_json::from_str(include_str!("../../public/data/economy-profiles.json")).unwrap();
        Economy::new(profiles.into_iter().find(|p| p.code == "FRA").unwrap())
    }
    #[test]
    fn progressive_brackets_do_not_tax_all_income_at_top_rate() {
        assert!(
            (progressive_tax(
                30000.,
                &[11497., 29315., 83823., 180294.],
                &[0., 11., 30., 41., 45.]
            ) - 2165.48)
                .abs()
                < 0.001
        );
    }
    #[test]
    fn baseline_reconciles_and_public_debt_is_a_stock() {
        let mut e = france();
        let a = e.accounts(&e.policy);
        assert!((a.revenue / e.gdp() * 100. - e.profile.revenue_ratio).abs() < 1e-9);
        assert!((a.spending / e.gdp() * 100. - e.profile.spending_ratio).abs() < 1e-9);
        let debt = e.debt;
        for h in 1..=8760 {
            e.tick(h, 8760.);
        }
        let deficit = e.ledger.spending - e.ledger.receipts;
        assert!((e.debt - debt - e.cash - deficit).abs() < 0.0001);
        assert!(e.real_gdp > e.profile.gdp_million);
        assert!(e.gdp() > e.real_gdp);
        assert!(e.valid());
    }
    #[test]
    fn voting_does_not_apply_in_pause_and_is_effective_at_midnight() {
        let mut e = france();
        let old = e.policy.clone();
        let mut p = old.clone();
        p.vat = 25.;
        e.queue(p.clone(), 0).unwrap();
        assert_eq!(e.policy, old);
        for h in 1..24 {
            e.tick(h, 8760.);
        }
        assert_eq!(e.policy, old);
        e.tick(24, 8760.);
        assert_eq!(e.policy, p);
        assert!(e.pending.is_none());
    }
    #[test]
    fn budgets_tax_changes_and_surpluses_have_coherent_effects() {
        let mut e = france();
        let mut p = e.policy.clone();
        p.vat = 25.;
        assert!(e.accounts(&p).revenue > e.accounts(&e.policy).revenue);
        p.ministry_multipliers = [0.25; 8];
        assert!(e.accounts(&p).balance > 0.);
        e.policy = p;
        e.debt = 1.;
        e.cash = 0.;
        e.tick(1, 8760.);
        assert_eq!(e.debt, 0.);
        assert!(e.cash > 0.);
        assert!(e.valid());
    }
    #[test]
    fn spending_effects_are_delayed_and_not_free_money() {
        let mut a = france();
        let mut b = a.clone();
        b.policy.ministry_multipliers[6] = 2.;
        let debt = b.debt;
        for h in 1..=8760 {
            a.tick(h, 8760.);
            b.tick(h, 8760.);
        }
        assert!(b.services[6] > a.services[6]);
        assert!(b.real_gdp > a.real_gdp);
        assert!(b.debt > debt);
        assert!(b.ledger.spending > a.ledger.spending);
    }
    #[test]
    fn all_countries_remain_finite_under_extreme_valid_policy() {
        let profiles: Vec<Profile> =
            serde_json::from_str(include_str!("../../public/data/economy-profiles.json")).unwrap();
        for p in profiles {
            let mut e = Economy::new(p);
            e.policy.vat = 40.;
            e.policy.corporate = 60.;
            e.policy.ministry_multipliers = [3.; 8];
            for h in 1..=8760 {
                e.tick(h, 8760.);
            }
            assert!(e.valid(), "{}", e.profile.code);
        }
    }
}





