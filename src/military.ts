export type UnitKind='infantry'|'armor'|'artillery'|'fighter'|'bomber'|'navy'|'air_defense';
export type MilitaryPolicy={readiness:number;mobilization:number;training:number;logistics:number;doctrine:'cautious'|'balanced'|'aggressive';protection:'strict'|'standard'};
export type MilitaryUnit={id:number;name:string;kind:UnitKind;strength:number;readiness:number;experience:number;morale:number;status:'reserve'|'moving'|'deployed'|'destroyed';front:number|null;arrives_hour:number|null;cooldown_until:number;refit_until:number|null;losses:number};
export type MilitaryFront={region_id:number;target:string;name:string;started_hour:number;status:string;stance:'hold'|'advance'|'assault'|'withdraw';commander:string;initial_enemy:number;enemy_strength:number;fortification:number;enemy_air:number;air_defense:number;enemy_supply:number;infrastructure:number;reconnaissance:number;recon_until:number|null;supply:number;air_control:number;friendly_losses:number;enemy_losses:number;civilian_losses:number;bombardments:number;last_battle_hour:number|null};
export type StrikeMode='air'|'artillery'|'naval';
export type StrikeTarget='military'|'logistics'|'air_defense'|'infrastructure';
export type MilitaryStrike={id:number;region_id:number;started_hour:number;kind:StrikeMode;target:StrikeTarget;intensity:number;units:number[];ordered_hour:number;execute_hour:number;status:string;cost:number;ammunition:number;fuel:number;damage:number;friendly_losses:number;civilian_losses:number;protection:string};
export type MilitaryState={initialized:boolean;policy:MilitaryPolicy;units:MilitaryUnit[];orders:{id:number;kind:UnitKind;count:number;cost:number;start_hour:number;finish_hour:number;status:string;work_hours?:number|null}[];shipments:{id:number;resource:string;quantity:number;cost:number;finish_hour:number;status:string}[];fronts:MilitaryFront[];strikes:MilitaryStrike[];ammunition:number;fuel:number;reserves:number;personnel_scale:number;annual_upkeep:number;annual_extra_cost:number;fatigue:number;reputation:number;home_damage:number;total_losses:number;civilian_losses:number;last_counterstrike:number|null};
export type MilitaryDecision=
 |{kind:'policy';policy:MilitaryPolicy}|{kind:'procure';unit_kind:UnitKind;count:number}|{kind:'cancel_order';id:number}
 |{kind:'deploy';unit:number;region_id:number}|{kind:'recall'|'reinforce';unit:number}|{kind:'supply';resource:'ammunition'|'fuel';quantity:number}
 |{kind:'stance';region_id:number;stance:MilitaryFront['stance']}|{kind:'recon';region_id:number}
 |{kind:'bombard';region_id:number;mode:StrikeMode;target:StrikeTarget;intensity:number;units:number[]}|{kind:'cancel_strike';id:number};
export const formations:{kind:UnitKind;label:string;branch:string;description:string;price:number;days:number;crew:number}[]=[
 {kind:'infantry',label:'Soldats',branch:'Terre',description:'Groupement terrestre pour tenir et occuper les régions.',price:45,days:30,crew:1000},
 {kind:'armor',label:'Blindés',branch:'Terre',description:'Groupement mobile pour les opérations terrestres.',price:120,days:90,crew:250},
 {kind:'artillery',label:'Artillerie',branch:'Terre',description:'Appui terrestre et bombardements d’artillerie.',price:65,days:60,crew:180},
 {kind:'fighter',label:'Chasse',branch:'Air',description:'Contrôle aérien et appui aux opérations.',price:180,days:120,crew:120},
 {kind:'bomber',label:'Bombardement',branch:'Air',description:'Escadrille dédiée aux opérations aériennes.',price:300,days:180,crew:180},
 {kind:'navy',label:'Groupe naval',branch:'Mer',description:'Groupement naval pour les opérations d’appui.',price:700,days:270,crew:600},
 {kind:'air_defense',label:'Défense antiaérienne',branch:'Terre',description:'Protection des forces déployées et du territoire.',price:90,days:90,crew:200},
];
export const militaryLabels:Record<string,string>={reserve:'Réserve',moving:'En transfert',deployed:'Déployée',destroyed:'Détruite',ordered:'En formation',shipping:'En livraison',delivered:'Livrée',pending:'En préparation',completed:'Terminée',cancelled:'Annulée',aborted:'Interrompue',hold:'Tenir la position',advance:'Avancer',assault:'Assaut',withdraw:'Se retirer',retreated:'Retrait',occupied:'Occupation',defeat:'Défaite',ceasefire:'Cessez-le-feu',active:'Front actif'};
export const strikeModes:Record<StrikeMode,string>={air:'Bombardement aérien',artillery:'Bombardement d’artillerie',naval:'Appui naval'};
export const strikeTargets:Record<StrikeTarget,string>={military:'Forces et fortifications',logistics:'Ravitaillement militaire',air_defense:'Défenses antiaériennes',infrastructure:'Infrastructures du front'};
