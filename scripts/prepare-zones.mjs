// Découpe chaque province de jeu en zones militaires (1 à MAX_ZONES selon sa superficie), à la manière
// des petites provinces de HOI4 : la ligne de front, les déplacements et les combats terrestres
// se jouent par zone ; propriété, économie et villes restent attachées à la province.
//
// Méthode : chaque zone est centrée sur une vraie ville et porte son nom. Les plus grandes villes de la
// province sont retenues tant qu'elles sont assez espacées ; les vides restants (campagne, désert,
// montagne) reçoivent des centres libres, répartis par k-moyennes. Chaque cellule de Voronoï des centres
// est ensuite découpée par le contour de la province. Déterministe : relancer le script redonne les mêmes zones.
//
// Sorties :
//  - public/data/zones.geojson : contours (id, province) pour la carte ;
//  - public/data/zones.json : centre, nom et zones voisines, lus par le moteur et par la carte.
import { access, readFile, writeFile } from 'node:fs/promises';
import mapshaper from 'mapshaper';

// Superficie visée pour une zone (km²) et nombre maximal de zones par province.
// Identifiant d'une zone : province × 100 + rang (1 à MAX_ZONES).
const ZONE_AREA = 5_500;
const MAX_ZONES = 27;
// Part maximale des zones centrées sur une ville (le reste comble les vides) et écart minimal entre deux
// villes retenues, en fraction de la largeur moyenne d'une zone.
const CITY_SHARE = 0.8;
const CITY_SPACING = 0.6;
const SAMPLES_PER_ZONE = 60;

// Les zones sont découpées dans les provinces détaillées (copie gardée par halve-borders.mjs) quand elle existe :
// leurs contours détaillés sont aussi écrits dans cette copie, puis `node scripts/halve-borders.mjs` allège
// provinces et zones ensemble, ce qui garde leurs frontières communes identiques.
const FULL = '.cache/full-borders';
const detailed = await access(`${FULL}/regions.geojson`).then(() => true, () => false);
const regions = JSON.parse(await readFile(detailed ? `${FULL}/regions.geojson` : 'public/data/regions.geojson', 'utf8'));
// Villes : la copie détaillée de GeoNames (environ 16 000 villes) quand elle existe, sinon les villes du jeu.
const detailedCities = await access('.cache/cities-detailed.geojson').then(() => true, () => false);
const cities = JSON.parse(await readFile(detailedCities ? '.cache/cities-detailed.geojson' : 'public/data/cities.geojson', 'utf8'));

// ---- Géométrie --------------------------------------------------------------
const polygonsOf = g => !g ? [] : g.type === 'Polygon' ? [g.coordinates] : g.type === 'MultiPolygon' ? g.coordinates : [];
function ringArea(ring) {
  let sum = 0;
  const lat = ring.reduce((s, p) => s + p[1], 0) / ring.length, kx = 111.32 * Math.cos(lat * Math.PI / 180), ky = 110.57;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) sum += (ring[j][0] * kx) * (ring[i][1] * ky) - (ring[i][0] * kx) * (ring[j][1] * ky);
  return Math.abs(sum) / 2;
}
const areaOf = g => polygonsOf(g).reduce((s, p) => s + Math.max(ringArea(p[0]) - p.slice(1).reduce((h, r) => h + ringArea(r), 0), 0), 0);
function inRing(x, y, ring) {
  let inside = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const [xi, yi] = ring[i], [xj, yj] = ring[j];
    if ((yi > y) !== (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi) inside = !inside;
  }
  return inside;
}
const inPolygons = (x, y, polygons) => polygons.some(p => inRing(x, y, p[0]) && !p.slice(1).some(r => inRing(x, y, r)));

// Générateur pseudo-aléatoire déterministe (mulberry32), graine = identifiant de province.
function random(seed) {
  let a = seed >>> 0;
  return () => { a = (a + 0x6D2B79F5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}

// Cellule de Voronoï du centre i dans le rectangle `box`, par découpes successives en demi-plans.
// Calcul en coordonnées projetées (x = lon·cos(lat moyenne)) pour des zones de forme régulière.
function voronoiCell(centers, i, box) {
  let poly = [[box[0], box[1]], [box[2], box[1]], [box[2], box[3]], [box[0], box[3]]];
  const [px, py] = centers[i];
  for (let j = 0; j < centers.length && poly.length; j++) {
    if (j === i) continue;
    const [qx, qy] = centers[j];
    // Demi-plan des points plus proches de p que de q : (q-p)·x <= (|q|²-|p|²)/2.
    const nx = qx - px, ny = qy - py, c = (qx * qx + qy * qy - px * px - py * py) / 2;
    const side = ([x, y]) => nx * x + ny * y - c;
    const next = [];
    for (let k = 0; k < poly.length; k++) {
      const a = poly[k], b = poly[(k + 1) % poly.length], sa = side(a), sb = side(b);
      if (sa <= 0) next.push(a);
      if ((sa < 0 && sb > 0) || (sa > 0 && sb < 0)) { const t = sa / (sa - sb); next.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]); }
    }
    poly = next;
  }
  return poly;
}

// ---- Découpage ----------------------------------------------------------------
const zones = [];          // { id, province, name, center }
const zoneFeatures = [];   // contours
const provinceName = p => p.name_fr || p.name || p.name_en || `Province ${p.id}`;
// Villes rangées sur une grille d'un degré, pour retrouver vite celles d'une province (par son contour).
const cityGrid = new Map();
for (const c of cities.features) {
  const [x, y] = c.geometry?.coordinates || [];
  if (!Number.isFinite(x) || !Number.isFinite(y)) continue;
  const key = `${Math.floor(x)}:${Math.floor(y)}`;
  if (!cityGrid.has(key)) cityGrid.set(key, []);
  cityGrid.get(key).push({ x, y, name: c.properties.NAME, population: Number(c.properties.POP_MAX) || 0 });
}
function citiesIn(polygons, box) {
  const found = [];
  for (let gx = Math.floor(box[0]); gx <= Math.floor(box[2]); gx++) for (let gy = Math.floor(box[1]); gy <= Math.floor(box[3]); gy++)
    for (const c of cityGrid.get(`${gx}:${gy}`) || []) if (inPolygons(c.x, c.y, polygons)) found.push(c);
  return found.sort((a, b) => b.population - a.population || a.name.localeCompare(b.name));
}
const round6 = v => Math.round(v * 1e6) / 1e6;
let processed = 0;
for (const feature of regions.features) {
  const p = feature.properties, polygons = polygonsOf(feature.geometry);
  if (!polygons.length) continue;
  const area = areaOf(feature.geometry);
  const k = Math.max(1, Math.min(MAX_ZONES, Math.round(area / ZONE_AREA)));
  // Points tirés à l'intérieur de la province.
  const all = polygons.flatMap(poly => poly[0]);
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  for (const [x, y] of all) { minX = Math.min(minX, x); maxX = Math.max(maxX, x); minY = Math.min(minY, y); maxY = Math.max(maxY, y); }
  const lat0 = (minY + maxY) / 2, kx = Math.max(Math.cos(lat0 * Math.PI / 180), 0.15);
  const rand = random(p.id * 2654435761);
  const samples = [];
  const wanted = SAMPLES_PER_ZONE * k;
  for (let tries = 0; samples.length < wanted && tries < wanted * 400; tries++) {
    const x = minX + rand() * (maxX - minX), y = minY + rand() * (maxY - minY);
    if (inPolygons(x, y, polygons)) samples.push([x * kx, y]);
  }
  if (!samples.length) for (const [x, y] of all) samples.push([x * kx, y]);
  const zoneCount = Math.min(k, samples.length);
  const d2 = (a, b) => (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2;
  // 1. Centres sur les plus grandes villes, assez espacées les unes des autres.
  const towns = citiesIn(polygons, [minX, minY, maxX, maxY]).map(c => ({ ...c, point: [c.x * kx, c.y] }));
  const spacing = CITY_SPACING * Math.sqrt(area / zoneCount) / 111;
  const cityLimit = zoneCount === 1 ? 1 : Math.max(1, Math.floor(zoneCount * CITY_SHARE));
  const seeds = [];
  for (const town of towns) {
    if (seeds.length >= cityLimit) break;
    if (seeds.every(s => d2(s.point, town.point) >= spacing * spacing)) seeds.push({ point: town.point, town });
  }
  // 2. Centres libres dans les plus grands vides : à chaque fois, le point tiré le plus éloigné des centres.
  while (seeds.length < zoneCount) {
    let pick = samples[0], far = -1;
    for (const s of samples) { const d = seeds.length ? Math.min(...seeds.map(c => d2(s, c.point))) : rand(); if (d > far) { far = d; pick = s; } }
    seeds.push({ point: pick, town: null });
  }
  // 3. Les centres libres glissent vers le milieu de leur part de province ; les villes restent fixes.
  const nearest = s => { let best = 0; for (let c = 1; c < seeds.length; c++) if (d2(s, seeds[c].point) < d2(s, seeds[best].point)) best = c; return best; };
  for (let iteration = 0; iteration < 20; iteration++) {
    const assignment = samples.map(nearest);
    let moved = false;
    seeds.forEach((seed, c) => {
      if (seed.town) return;
      const members = samples.filter((_, i) => assignment[i] === c);
      if (!members.length) return;
      const next = [members.reduce((s, m) => s + m[0], 0) / members.length, members.reduce((s, m) => s + m[1], 0) / members.length];
      if (d2(next, seed.point) > 1e-12) moved = true;
      seed.point = next;
    });
    if (!moved) break;
  }
  const centers = seeds.map(s => s.point);
  const assignment = samples.map(nearest);
  // Centre affiché : la ville elle-même, sinon le point tiré le plus proche du centre libre (donc dans la zone).
  const anchors = seeds.map((seed, index) => {
    if (seed.town) return [round6(seed.town.x), round6(seed.town.y)];
    const members = samples.filter((_, i) => assignment[i] === index);
    const best = (members.length ? members : samples).reduce((a, b) => d2(a, seed.point) <= d2(b, seed.point) ? a : b);
    return [round6(best[0] / kx), round6(best[1])];
  });
  // Nom : la ville centre ; pour un centre libre, la plus grande ville de sa zone, sinon « province, secteur n ».
  const base = provinceName(p);
  const ids = centers.map((_, i) => p.id * 100 + i + 1);
  let sector = 0;
  seeds.forEach((seed, i) => {
    const town = seed.town || towns.find(c => nearest(c.point) === i);
    const name = zoneCount === 1 ? (town ? `${town.name} (${base})` : base) : town ? `${town.name} (${base})` : `${base}, secteur ${++sector}`;
    zones.push({ id: ids[i], province: p.id, name, center: anchors[i] });
  });
  if (zoneCount === 1) {
    zoneFeatures.push({ type: 'Feature', id: ids[0], properties: { id: ids[0], province: p.id }, geometry: feature.geometry });
    continue;
  }
  // Cellules de Voronoï (repassées en degrés) découpées par le contour de la province.
  const pad = 1;
  const box = [minX * kx - pad, minY - pad, maxX * kx + pad, maxY + pad];
  const cells = { type: 'FeatureCollection', features: centers.map((_, i) => {
    const ring = voronoiCell(centers, i, box).map(([x, y]) => [round6(x / kx), round6(y)]);
    ring.push(ring[0]);
    return { type: 'Feature', properties: { id: ids[i], province: p.id }, geometry: { type: 'Polygon', coordinates: [ring] } };
  }) };
  const province = { type: 'FeatureCollection', features: [{ type: 'Feature', properties: {}, geometry: feature.geometry }] };
  const out = await mapshaper.applyCommands('-i cells.json province.json combine-files -clip province target=cells -o cells-out.json format=geojson precision=0.0001 target=cells', { 'cells.json': JSON.stringify(cells), 'province.json': JSON.stringify(province) });
  const clipped = JSON.parse(out['cells-out.json']);
  for (const f of clipped.features) if (f.geometry) zoneFeatures.push({ type: 'Feature', id: f.properties.id, properties: { id: f.properties.id, province: p.id }, geometry: f.geometry });
  if (++processed % 100 === 0) console.log(`${processed} provinces découpées…`);
}

// Zones sans contour après découpe (cellule hors de la province) : retirées.
const drawn = new Set(zoneFeatures.map(f => f.properties.id));
const kept = zones.filter(z => drawn.has(z.id));

// ---- Voisinage : au moins deux sommets communs (arrondis au millième de degré) ----
const owners = new Map();
for (const f of zoneFeatures) {
  const keys = new Set();
  for (const poly of polygonsOf(f.geometry)) for (const ring of poly) for (const [x, y] of ring) keys.add(`${Math.round(x * 1000)},${Math.round(y * 1000)}`);
  for (const key of keys) { if (!owners.has(key)) owners.set(key, []); owners.get(key).push(f.properties.id); }
}
const shared = new Map();
for (const list of owners.values()) {
  if (list.length < 2 || list.length > 12) continue;
  for (let i = 0; i < list.length; i++) for (let j = i + 1; j < list.length; j++) {
    const a = Math.min(list[i], list[j]), b = Math.max(list[i], list[j]), key = `${a}:${b}`;
    shared.set(key, (shared.get(key) || 0) + 1);
  }
}
const neighbors = new Map(kept.map(z => [z.id, []]));
for (const [key, count] of shared) {
  if (count < 2) continue;
  const [a, b] = key.split(':').map(Number);
  if (neighbors.has(a) && neighbors.has(b)) { neighbors.get(a).push(b); neighbors.get(b).push(a); }
}
for (const list of neighbors.values()) list.sort((a, b) => a - b);

const zoneText = JSON.stringify({ type: 'FeatureCollection', features: zoneFeatures });
await writeFile('public/data/zones.geojson', zoneText);
if (detailed) await writeFile(`${FULL}/zones.geojson`, zoneText);
await writeFile('public/data/zones.json', JSON.stringify({ version: 2, zone_area: ZONE_AREA, zones: kept.map(z => ({ ...z, neighbors: neighbors.get(z.id) })) }));
const isolated = kept.filter(z => !neighbors.get(z.id).length).length;
console.log(`${regions.features.length} provinces → ${kept.length} zones (${isolated} sans voisine terrestre).`);
