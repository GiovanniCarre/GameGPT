// Regroupe les subdivisions administratives de Natural Earth (jusqu’à 232 pour le
// Royaume-Uni) en un nombre limité de provinces de jeu par pays.
//
// Compatibilité des sauvegardes : chaque province garde l’identifiant d’une de ses
// anciennes subdivisions (la plus urbanisée). Les autres identifiants sont listés dans
// public/data/region-aliases.json ; le moteur les remplace au chargement d’une partie.
//
// Le script relit toujours la carte détaillée (copiée dans .cache au premier passage),
// il peut donc être relancé sans dégrader les données.
import { copyFile, mkdir, readFile, writeFile, access } from 'node:fs/promises';
import mapshaper from 'mapshaper';

// Carte GameGPT v2 : découpage propre au jeu. Les sauvegardes de l’ancienne carte sont refusées
// par le moteur, aucun alias n’est donc produit.
const MAP_VERSION = 2;
// Une seule ville par province (sa capitale), plus les capitales nationales et les mégapoles.
const PER_PROVINCE_CITIES = 1;
const MEGACITY_POPULATION = 2_000_000;
const MAX_MEGACITIES_PER_PROVINCE = 2;
// Superficie d’un pays nécessaire pour chaque province (km²).
const COUNTRY_AREA_PER_PROVINCE = 20_000;
// Aucune province plus petite (villes-États, enclaves, petites îles), sauf pays entier plus petit.
const MIN_PROVINCE_AREA = 3_000;
// Les régions françaises sont déjà les 18 régions officielles fusionnées par prepare-data.
const UNCHANGED = new Set(['FRA']);

await mkdir('.cache', { recursive: true });
const manifest = JSON.parse(await readFile('public/data/manifest.json', 'utf8'));
const detailedRegions = '.cache/regions-detailed.geojson', detailedCities = '.cache/cities-detailed.geojson';
const exists = path => access(path).then(() => true, () => false);
if (!manifest.datasets.regions?.simplified) {
  // Les fichiers publics sont encore détaillés : on les conserve comme source.
  await copyFile('public/data/regions.geojson', detailedRegions);
  await copyFile('public/data/cities.geojson', detailedCities);
} else if (!(await exists(detailedRegions)) || !(await exists(detailedCities))) {
  throw new Error('Carte détaillée absente de .cache : relancez « npm run data » pour la régénérer.');
}
const regions = JSON.parse(await readFile(detailedRegions, 'utf8'));
const cities = JSON.parse(await readFile(detailedCities, 'utf8'));
const countries = JSON.parse(await readFile('public/data/countries.geojson', 'utf8'));
const population = new Map(countries.features.map(f => [f.properties.ADM0_A3, Number(f.properties.POP_EST) || 0]));
const countryNames = new Map(countries.features.map(f => [f.properties.ADM0_A3, f.properties.NAME_FR || f.properties.ADMIN]));

// ---- Mesures par subdivision -------------------------------------------------
function polygonsOf(geometry) {
  if (!geometry) return [];
  return geometry.type === 'Polygon' ? [geometry.coordinates] : geometry.type === 'MultiPolygon' ? geometry.coordinates : [];
}
function ringArea(ring) {
  // Aire approchée en km², suffisante pour équilibrer les regroupements.
  let sum = 0;
  const lat = ring.reduce((s, p) => s + p[1], 0) / ring.length, kx = 111.32 * Math.cos(lat * Math.PI / 180), ky = 110.57;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) sum += (ring[j][0] * kx) * (ring[i][1] * ky) - (ring[i][0] * kx) * (ring[j][1] * ky);
  return Math.abs(sum) / 2;
}
function measure(geometry) {
  let area = 0, cx = 0, cy = 0;
  for (const polygon of polygonsOf(geometry)) {
    const outer = ringArea(polygon[0]);
    const holes = polygon.slice(1).reduce((s, r) => s + ringArea(r), 0);
    const a = Math.max(outer - holes, 0);
    const ring = polygon[0];
    cx += a * ring.reduce((s, p) => s + p[0], 0) / ring.length;
    cy += a * ring.reduce((s, p) => s + p[1], 0) / ring.length;
    area += a;
  }
  return { area, center: area > 0 ? [cx / area, cy / area] : null };
}
const urban = new Map();
for (const city of cities.features) {
  const id = city.properties.REGION_ID;
  if (id != null) urban.set(id, (urban.get(id) || 0) + (Number(city.properties.POP_MAX) || 0));
}
const units = regions.features.map(f => {
  const p = f.properties, m = measure(f.geometry);
  return { id: p.id, feature: f, country: p.adm0_a3, group: typeof p.region === 'string' ? p.region.trim() : '', area: m.area, urban: urban.get(p.id) || 0,
    center: m.center || (p.longitude != null ? [p.longitude, p.latitude] : [0, 0]) };
});
const byId = new Map(units.map(u => [u.id, u]));

// Voisinage : au moins deux sommets communs, comme le calcul de front du moteur.
const vertices = new Map();
for (const u of units) {
  const seen = new Set();
  for (const polygon of polygonsOf(u.feature.geometry)) for (const ring of polygon) for (const [x, y] of ring) {
    const key = `${Math.round(x * 1000)}:${Math.round(y * 1000)}`;
    if (seen.has(key)) continue;
    seen.add(key);
    if (!vertices.has(key)) vertices.set(key, []);
    vertices.get(key).push(u.id);
  }
}
const shared = new Map();
for (const ids of vertices.values()) for (let a = 0; a < ids.length; a++) for (let b = a + 1; b < ids.length; b++) {
  const key = ids[a] < ids[b] ? `${ids[a]}:${ids[b]}` : `${ids[b]}:${ids[a]}`;
  shared.set(key, (shared.get(key) || 0) + 1);
}
const neighbors = new Map(units.map(u => [u.id, new Set()]));
for (const [key, count] of shared) {
  if (count < 2) continue;
  const [a, b] = key.split(':').map(Number);
  if (byId.get(a).country !== byId.get(b).country) continue;
  neighbors.get(a).add(b); neighbors.get(b).add(a);
}

// ---- Nombre de provinces visé ---------------------------------------------
function target(code, area, count) {
  const tiers = [[1_000, 1], [10_000, 1], [40_000, 2], [120_000, 3], [200_000, 5], [600_000, 7], [2_000_000, 9]];
  let value = tiers.find(([limit]) => area < limit)?.[1] ?? 11;
  if ((population.get(code) || 0) > 100_000_000) value += 2;
  // Un petit pays n’a que quelques provinces : 2 pour la Slovénie, 3 pour la Belgique.
  value = Math.min(value, Math.max(1, Math.floor(area / COUNTRY_AREA_PER_PROVINCE)));
  return Math.min(count, value);
}

// ---- Regroupement par pays --------------------------------------------------
const countriesUnits = new Map();
for (const u of units) {
  if (!countriesUnits.has(u.country)) countriesUnits.set(u.country, []);
  countriesUnits.get(u.country).push(u);
}
const assignment = new Map(); // ancien id -> id de la province
const provinces = [];
const distance = (a, b) => Math.hypot((a[0] - b[0]) * Math.cos((a[1] + b[1]) * Math.PI / 360), a[1] - b[1]);
for (const [code, list] of countriesUnits) {
  const totalArea = list.reduce((s, u) => s + u.area, 0) || 1;
  const totalUrban = list.reduce((s, u) => s + u.urban, 0);
  const weightOf = u => totalUrban > 0 ? .5 * u.area / totalArea + .5 * u.urban / totalUrban : u.area / totalArea;
  const goal = UNCHANGED.has(code) ? list.length : target(code, totalArea, list.length);
  // Les regroupements officiels de Natural Earth (régions anglaises, régions italiennes…)
  // servent de point de départ quand ils sont plus fins que l’objectif.
  const groups = new Set(list.map(u => u.group));
  const seeded = list.length > goal && list.every(u => u.group) && groups.size >= goal && groups.size < list.length;
  let clusters;
  if (seeded) {
    const map = new Map();
    for (const u of list) { if (!map.has(u.group)) map.set(u.group, []); map.get(u.group).push(u); }
    clusters = [...map.values()].map(members => ({ members }));
  } else clusters = list.map(u => ({ members: [u] }));
  const owner = new Map();
  const refresh = c => {
    c.weight = c.members.reduce((s, u) => s + weightOf(u), 0);
    c.area = c.members.reduce((s, u) => s + u.area, 0);
    const area = c.area || c.members.length;
    c.center = [0, 1].map(k => c.members.reduce((s, u) => s + u.center[k] * (u.area || 1), 0) / area);
    c.groups = new Set(c.members.map(u => u.group).filter(Boolean));
    for (const u of c.members) owner.set(u.id, c);
  };
  clusters.forEach(refresh);
  const tooSmall = () => clusters.length > 1 && clusters.some(c => c.area < MIN_PROVINCE_AREA);
  while (clusters.length > goal || (!UNCHANGED.has(code) && tooSmall())) {
    clusters.sort((a, b) => a.weight - b.weight || a.members[0].id - b.members[0].id);
    const touching = c => {
      const found = new Set();
      for (const u of c.members) for (const id of neighbors.get(u.id)) { const other = owner.get(id); if (other && other !== c) found.add(other); }
      return found;
    };
    // Une île importante (Irlande du Nord, Sicile…) reste une province tant que des
    // territoires voisins peuvent encore être regroupés par la terre.
    const small = clusters.length > goal
      ? clusters.find(c => c.weight < .3 / goal || touching(c).size > 0) || clusters[0]
      : [...clusters].sort((a, b) => a.area - b.area)[0];
    const adjacent = touching(small);
    const candidates = adjacent.size ? [...adjacent] : clusters.filter(c => c !== small);
    let best = null, bestScore = Infinity;
    for (const c of candidates) {
      const related = !seeded && [...c.groups].some(g => small.groups.has(g));
      const score = (small.weight + c.weight) * (related ? .6 : 1) * (adjacent.size ? 1 : 1 + distance(small.center, c.center));
      if (score < bestScore || (score === bestScore && c.members[0].id < best.members[0].id)) { best = c; bestScore = score; }
    }
    best.members.push(...small.members);
    refresh(best);
    clusters.splice(clusters.indexOf(small), 1);
  }
  for (const c of clusters) {
    const rep = [...c.members].sort((a, b) => b.urban - a.urban || b.area - a.area || a.id - b.id)[0];
    for (const u of c.members) assignment.set(u.id, rep.id);
    provinces.push({ id: rep.id, rep, members: c.members, seeded });
  }
}

// ---- Géométries fusionnées --------------------------------------------------
const tagged = { type: 'FeatureCollection', features: regions.features.map(f => ({ type: 'Feature', properties: { pid: assignment.get(f.properties.id) }, geometry: f.geometry })) };
const dissolved = await mapshaper.applyCommands('-i input.geojson -dissolve pid -o output.geojson precision=0.0001', { 'input.geojson': JSON.stringify(tagged) });
const shapes = new Map(JSON.parse(dissolved['output.geojson'].toString()).features.map(f => [f.properties.pid, f.geometry]));

const features = provinces.sort((a, b) => a.id - b.id).map(province => {
  const { rep, members } = province;
  const base = rep.feature.properties;
  if (members.length === 1) return { type: 'Feature', id: province.id, properties: { ...base }, geometry: shapes.get(province.id) ?? rep.feature.geometry };
  // Nom : le regroupement officiel le plus important, sinon la subdivision principale.
  const weights = new Map();
  for (const u of members) if (u.group) weights.set(u.group, (weights.get(u.group) || 0) + u.urban + u.area);
  const official = [...weights.entries()].sort((a, b) => b[1] - a[1])[0]?.[0];
  // Un regroupement officiel ne nomme la province que s’il n’est pas partagé avec une autre.
  const useGroup = official && units.every(u => u.country !== rep.country || u.group !== official || assignment.get(u.id) === province.id);
  const alone = provinces.every(other => other === province || other.rep.country !== rep.country);
  const country = countryNames.get(rep.country);
  const name = alone && country ? country : useGroup ? official : base.name_fr || base.name;
  const geometry = shapes.get(province.id);
  const center = measure(geometry).center || rep.center;
  const parts = [...members].sort((a, b) => b.urban - a.urban || a.id - b.id).map(u => u.feature.properties.name_fr || u.feature.properties.name).filter(Boolean);
  return { type: 'Feature', id: province.id, geometry, properties: {
    name, name_fr: name, name_en: alone && country ? base.admin || country : useGroup ? official : base.name_en || base.name, admin: base.admin, adm0_a3: base.adm0_a3, iso_a2: base.iso_a2,
    iso_3166_2: base.iso_3166_2, type: 'Province', type_en: 'Province', region: official || base.region, latitude: +center[1].toFixed(4), longitude: +center[0].toFixed(4),
    parts: parts.join(', '), subdivisions: members.length, id: province.id,
  } };
});

// ---- Villes : rattachement et classement dans les nouvelles provinces --------
const names = new Map(features.map(f => [f.properties.id, f.properties.name_fr || f.properties.name]));
const ranked = new Map();
const extra = [];
for (const city of cities.features) {
  const p = city.properties;
  const province = p.REGION_ID == null ? null : assignment.get(p.REGION_ID) ?? null;
  const item = { ...city, properties: { ...p, REGION_ID: province, ADM1NAME: province == null ? p.ADM1NAME : names.get(province) } };
  if (province == null || p.REGION_RANK <= 0) { extra.push(item); continue; }
  if (!ranked.has(province)) ranked.set(province, []);
  ranked.get(province).push(item);
}
const kept = [];
for (const list of ranked.values()) {
  list.sort((a, b) => b.properties.POP_MAX - a.properties.POP_MAX || String(a.properties.PLACE_ID).localeCompare(String(b.properties.PLACE_ID)));
  const seen = new Set();
  for (const city of list) {
    const capital = city.properties.FEATURECLA === 'Admin-0 capital';
    const main = seen.size < PER_PROVINCE_CITIES;
    const megacity = city.properties.POP_MAX >= MEGACITY_POPULATION && seen.size < PER_PROVINCE_CITIES + MAX_MEGACITIES_PER_PROVINCE;
    if ((main || megacity) && !seen.has(city.properties.NAME)) {
      seen.add(city.properties.NAME);
      city.properties.REGION_RANK = seen.size;
      kept.push(city);
    } else if (capital) { city.properties.REGION_RANK = 0; kept.push(city); }
  }
}
const cityFeatures = [...kept, ...extra].map((city, id) => {
  const p = city.properties;
  p.SCALERANK = p.FEATURECLA === 'Admin-0 capital' ? 0 : p.REGION_RANK === 1 ? 2 : 5;
  p.id = id;
  return { ...city, id };
});

// ---- Écriture ----------------------------------------------------------------
const aliases = {};
const regionsOutput = `{"type":"FeatureCollection", "features": [\n${features.map(f => JSON.stringify(f)).join(',\n')}\n]}`;
const citiesOutput = JSON.stringify({ type: 'FeatureCollection', features: cityFeatures });
await writeFile('public/data/regions.geojson', regionsOutput);
await writeFile('public/data/cities.geojson', citiesOutput);
await writeFile('public/data/region-aliases.json', JSON.stringify({ version: MAP_VERSION, source_regions: units.length, provinces: features.length, aliases }));
manifest.datasets.regions = { ...manifest.datasets.regions, count: features.length, bytes: Buffer.byteLength(regionsOutput),
  simplified: { sourceCount: units.length, mapVersion: MAP_VERSION, preparedAt: new Date().toISOString() } };
const counts = [...ranked.keys()].map(id => cityFeatures.filter(c => c.properties.REGION_ID === id && c.properties.REGION_RANK > 0).length);
const { regionsWithFive, ...previousCities } = manifest.datasets.cities;
manifest.datasets.cities = { ...previousCities, count: cityFeatures.length, bytes: Buffer.byteLength(citiesOutput), perRegionLimit: PER_PROVINCE_CITIES,
  megacityPopulation: MEGACITY_POPULATION, regionsAtLimit: counts.filter(n => n === PER_PROVINCE_CITIES).length,
  regionsWithFewer: counts.filter(n => n > 0 && n < PER_PROVINCE_CITIES).length, regionsWithoutCities: features.length - counts.filter(n => n > 0).length };
await writeFile('public/data/manifest.json', JSON.stringify(manifest, null, 2));
const largest = [...countriesUnits.keys()].map(code => [code, features.filter(f => f.properties.adm0_a3 === code).length]).sort((a, b) => b[1] - a[1]).slice(0, 8);
console.log(`${units.length} subdivisions → ${features.length} provinces ; ${cities.features.length} → ${cityFeatures.length} villes.`);
console.log(`Pays les plus découpés : ${largest.map(([c, n]) => `${c} ${n}`).join(', ')}`);
