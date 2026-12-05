import {readFile, writeFile, mkdir} from 'node:fs/promises';
await mkdir('.cache/economy', {recursive:true});
const indicators = {gdp_million:'NGDPD',growth:'NGDP_RPCH',inflation:'PCPIPCH',unemployment:'LUR',debt_ratio:'GGXWDG_NGDP',revenue_ratio:'GGR_G01_GDP_PT',spending_ratio:'G_X_G01_GDP_PT',population:'LP'};
const series = {};
const results = await Promise.allSettled(Object.entries(indicators).map(async ([field,id]) => {
  const file = `.cache/economy/${id}.json`;
  let data;
  try {data=JSON.parse(await readFile(file,'utf8'));}
  catch {const response=await fetch(`https://www.imf.org/external/datamapper/api/v2/${id}`,{signal:AbortSignal.timeout(45000)}); if(!response.ok) throw Error(`${id}: ${response.status}`); data=await response.json(); if(!data.values?.[id]) throw Error(`Missing ${id}`); await writeFile(file,JSON.stringify(data));}
  series[field]={id,values:data.values[id],label:data.indicators?.[id]?.label,source:data.indicators?.[id]?.source};
}));
for(const r of results) if(r.status==='rejected') throw r.reason;
const countries=JSON.parse(await readFile('public/data/playable-countries.json','utf8'));
const geography=JSON.parse(await readFile('public/data/countries.geojson','utf8'));
const aliases={KOS:'UVK',PSX:'WBG'};
const defaults={growth:2,inflation:2.5,unemployment:8,debt_ratio:60,revenue_ratio:30,spending_ratio:33};
const profiles=countries.map(country=>{
  const geo=geography.features.find(f=>f.properties.id===country.feature_id).properties;
  const code=aliases[country.code]||geo.ISO_A3||country.code;
  const profile={code:country.code,currency:'USD',sources:[],assumptions:[],imported_at:new Date().toISOString()};
  for(const [field,descriptor] of Object.entries(series)) {
    const values=descriptor.values[code]||descriptor.values[country.code]||{};
    const year=[2024,2023,2022,2021,2020].find(y=>typeof values[y]==='number' && Number.isFinite(values[y]) && (['population','gdp_million'].includes(field)?values[y]>0:true));
    if(year) {profile[field]=values[year]*(field==='gdp_million'?1000:field==='population'?1e6:1); profile.sources.push({field,year,label:descriptor.label,source:descriptor.source||'FMI DataMapper',url:`https://www.imf.org/external/datamapper/${descriptor.id}`});}
    else {profile[field]=field==='population'?country.population:field==='gdp_million'?Math.max(1,geo.GDP_MD>0?geo.GDP_MD:country.population*.01):defaults[field];profile.assumptions.push(field);}
  }
  profile.debt_ratio=Math.max(0,profile.debt_ratio);
  profile.interest_ratio=Math.min(profile.spending_ratio*.15,profile.debt_ratio*.035);
  profile.deflator=profile.inflation;
  profile.assumptions.push('interest_ratio','deflator','tax_bases','ministry_allocation','behavioral_coefficients');
  return profile;
});
const france=profiles.find(p=>p.code==='FRA');
Object.assign(france,{currency:'EUR',gdp_million:2919900,debt_ratio:3305300/2919900*100,growth:1.2,inflation:2,deflator:2.1,unemployment:7.4,revenue_ratio:51.4,spending_ratio:57.2,interest_ratio:58000/2919900*100});
france.sources=france.sources.filter(s=>s.field==='population');
for(const [fields,url,label] of [
  [['gdp_million','growth','deflator'],'https://www.insee.fr/fr/statistiques/8574058','Insee · comptes de la Nation 2024, publication mai 2025'],
  [['debt_ratio','revenue_ratio','spending_ratio'],'https://www.insee.fr/fr/statistiques/8574492','Insee · finances publiques 2024, publication mai 2025'],
  [['interest_ratio'],'https://www.insee.fr/fr/statistiques/8574492','Insee · charge d’intérêts 2024'],
  [['inflation'],'https://www.insee.fr/fr/statistiques/8330913','Insee · IPC moyen 2024'],
  [['unemployment'],'https://www.insee.fr/fr/statistiques/8376894','Insee · marché du travail 2024']]) for(const field of fields) france.sources.push({field,year:2024,label,source:'Insee',url});
france.assumptions=france.assumptions.filter(f=>!['interest_ratio','deflator'].includes(f));
await writeFile('public/data/economy-profiles.json',JSON.stringify(profiles,null,2));
console.log(`${profiles.length} economic profiles. ${profiles.filter(p=>!p.assumptions.includes('debt_ratio')).length} with sourced public debt. Historical references <=2024, remaining assumptions explicit.`);
