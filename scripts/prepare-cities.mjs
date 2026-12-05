import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { unzipSync } from 'fflate';

await mkdir('.cache', { recursive: true });
const url = 'https://download.geonames.org/export/dump/cities500.zip';
let archive;
try { archive = await readFile('.cache/cities500.zip'); }
catch {
  console.log('Downloading GeoNames cities500…');
  const response = await fetch(url);
  if (!response.ok) throw new Error(`GeoNames: HTTP ${response.status}`);
  archive = Buffer.from(await response.arrayBuffer());
  await writeFile('.cache/cities500.zip', archive);
}
const text = new TextDecoder().decode(unzipSync(archive)['cities500.txt']);
const regions = JSON.parse(await readFile('public/data/regions.geojson', 'utf8'));
const countries = JSON.parse(await readFile('public/data/countries.geojson', 'utf8'));
const rawRegions = JSON.parse(await readFile('.cache/ne_10m_admin_1_states_provinces.geojson', 'utf8'));
const lookup = new Map(regions.features.map(f => [f.properties.iso_3166_2, f]));
const france = new Map(regions.features.filter(f => f.properties.adm0_a3 === 'FRA').map(f => [f.properties.region, f]));
const countriesByCode = new Map(countries.features.map(f => [f.properties.ADM0_A3, f]));
const isoCountries = new Map(countries.features.filter(f => f.properties.ISO_A2 !== '-99').map(f => [f.properties.ISO_A2, f]));
for (const r of regions.features) isoCountries.set(r.properties.iso_a2, countriesByCode.get(r.properties.adm0_a3));
const grid = new Map();
function key(x, y) { return `${Math.floor(x)}:${Math.floor(y)}`; }
function ringContains(ring, x, y) {
  let inside = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const [xi, yi] = ring[i], [xj, yj] = ring[j];
    if ((yi > y) !== (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi) inside = !inside;
  }
  return inside;
}
for (const raw of rawRegions.features) {
  const target = raw.properties.adm0_a3 === 'FRA' ? france.get(raw.properties.region) : lookup.get(raw.properties.iso_3166_2);
  if (!target || !raw.geometry) continue;
  const polygons = raw.geometry.type === 'Polygon' ? [raw.geometry.coordinates] : raw.geometry.coordinates;
  for (const polygon of polygons) {
    const ring = polygon[0];
    const bbox = ring.reduce((b, p) => [Math.min(b[0], p[0]), Math.min(b[1], p[1]), Math.max(b[2], p[0]), Math.max(b[3], p[1])], [180, 90, -180, -90]);
    const item = { polygon, bbox, region: target };
    for (let x = Math.floor(bbox[0]); x <= Math.floor(bbox[2]); x++) for (let y = Math.floor(bbox[1]); y <= Math.floor(bbox[3]); y++) {
      const k = key(x, y); if (!grid.has(k)) grid.set(k, []); grid.get(k).push(item);
    }
  }
}
let cities = text.trim().split('\n').map(line => {
  const c = line.split('\t');
  return { geoname: Number(c[0]), name: c[1], ascii: c[2], lat: Number(c[4]), lng: Number(c[5]), type: c[7], iso: c[8], population: Number(c[14]), modified: c[18] };
}).filter(c => ['PPL', 'PPLA', 'PPLA2', 'PPLA3', 'PPLA4', 'PPLA5', 'PPLC', 'PPLG'].includes(c.type));
// Official French communes avoid treating Paris/Marseille arrondissements as cities,
// and use their administrative region even when a coastal center lies outside NE's coast.
const frenchUrl = 'https://geo.api.gouv.fr/communes?fields=nom,population,centre,codeRegion,code,type&format=geojson';
const frenchCodes = { '84': 'ARA', '27': 'BFC', '53': 'BRE', '24': 'CVL', '94': 'COR', '44': 'GES', '32': 'HDF', '11': 'IDF', '28': 'NOR', '75': 'NAQ', '76': 'OCC', '52': 'PDL', '93': 'PAC', '03': 'GF', '01': 'GP', '02': 'MQ', '06': 'YT', '04': 'RE' };
let french;
try { french = JSON.parse(await readFile('.cache/french-communes.geojson', 'utf8')); }
catch {
  const collections = await Promise.all(Object.keys(frenchCodes).map(async code => {
    const response = await fetch(`${frenchUrl}&codeRegion=${code}`);
    if (!response.ok) throw new Error(`French communes ${code}: HTTP ${response.status}`);
    return response.json();
  }));
  french = { type: 'FeatureCollection', features: collections.flatMap(c => c.features) };
  await writeFile('.cache/french-communes.geojson', JSON.stringify(french));
}
const frenchCities = french.features.filter(f => f.geometry?.type === 'Point' && frenchCodes[f.properties.codeRegion] && f.properties.type !== 'arrondissement-municipal').map(f => ({ geoname: `FR-${f.properties.code}`, name: f.properties.nom, ascii: f.properties.nom, lat: f.geometry.coordinates[1], lng: f.geometry.coordinates[0], type: f.properties.code === '75056' ? 'PPLC' : 'PPL', iso: 'FR', population: f.properties.population || 0, modified: null, officialRegion: lookup.get(`FR-${frenchCodes[f.properties.codeRegion]}`), populationSource: 'API Découpage administratif · communes françaises' }));
cities = [...cities, ...frenchCities].sort((a, b) => b.population - a.population || String(a.geoname).localeCompare(String(b.geoname)));
const buckets = new Map(regions.features.map(f => [f.properties.id, []]));
const capitals = [];
let matched = 0;
for (const city of cities) {
  const hit = city.officialRegion ? { region: city.officialRegion } : (grid.get(key(city.lng, city.lat)) || []).find(item => {
    const [minX, minY, maxX, maxY] = item.bbox;
    return city.lng >= minX && city.lng <= maxX && city.lat >= minY && city.lat <= maxY && ringContains(item.polygon[0], city.lng, city.lat) && !item.polygon.slice(1).some(hole => ringContains(hole, city.lng, city.lat));
  });
  if (hit?.region.properties.adm0_a3 === 'FRA' && !city.officialRegion) continue;
  if (hit) {
    matched++;
    const bucket = buckets.get(hit.region.properties.id);
    if (bucket.length < 5 && !bucket.some(c => c.name === city.name)) bucket.push({ ...city, region: hit.region });
  }
  if (city.type === 'PPLC') capitals.push({ ...city, region: hit?.region });
}
const selected = new Map();
for (const [regionId, list] of buckets) list.forEach((c, rank) => selected.set(c.geoname, { ...c, rank: rank + 1, regionId }));
for (const capital of capitals) if (!selected.has(capital.geoname)) selected.set(capital.geoname, { ...capital, rank: 0, regionId: capital.region?.properties.id ?? null });
const features = [...selected.values()].map((city, id) => {
  const r = city.region?.properties;
  const country = r ? countriesByCode.get(r.adm0_a3) : isoCountries.get(city.iso);
  return { type: 'Feature', id, properties: { id, PLACE_ID: city.geoname, NAME: city.name, NAME_ASCII: city.ascii, ADM0NAME: country?.properties.ADMIN || city.iso, ADM0_A3: country?.properties.ADM0_A3 || city.iso, ADM1NAME: r?.name_fr || r?.name || '', REGION_ID: city.regionId, REGION_RANK: city.rank, POP_MAX: city.population, POP_SOURCE: city.populationSource || 'GeoNames', MODIFIED: city.modified, SCALERANK: city.type === 'PPLC' ? 0 : city.rank <= 1 ? 2 : 5, FEATURECLA: city.type === 'PPLC' ? 'Admin-0 capital' : 'Populated place' }, geometry: { type: 'Point', coordinates: [city.lng, city.lat] } };
});
const output = JSON.stringify({ type: 'FeatureCollection', features });
await writeFile('public/data/cities.geojson', output);
// Source categories describe boundaries, not whether a territory can be played.
const playable = countries.features.filter(f => (['Sovereign country', 'Country', 'Sovereignty', 'Disputed'].includes(f.properties.TYPE) || ['PSX','SAH'].includes(f.properties.ADM0_A3)) && f.properties.POP_EST > 0).map(f => ({ code: f.properties.ADM0_A3, name: f.properties.NAME_FR || f.properties.ADMIN, continent: f.properties.CONTINENT, population: f.properties.POP_EST, feature_id: f.properties.id })).sort((a, b) => a.name.localeCompare(b.name, 'fr'));
await writeFile('public/data/playable-countries.json', JSON.stringify(playable));
const manifest = JSON.parse(await readFile('public/data/manifest.json', 'utf8'));
const counts = [...buckets.values()].map(list => list.length);
manifest.datasets.cities = { count: features.length, bytes: Buffer.byteLength(output), upstream: url, source: 'GeoNames cities500', license: 'CC BY 4.0', importedAt: new Date().toISOString(), perRegionLimit: 5, regionsWithFive: counts.filter(n => n === 5).length, regionsWithFewer: counts.filter(n => n > 0 && n < 5).length, regionsWithoutCities: counts.filter(n => n === 0).length, candidateCities: cities.length, geographicallyMatched: matched };
manifest.datasets.cities.frenchSource = { source: 'API Découpage administratif', url: frenchUrl, license: 'Licence Ouverte 2.0', regions: 18 };
await writeFile('public/data/manifest.json', JSON.stringify(manifest, null, 2));
console.log(`${features.length} local cities; ${manifest.datasets.cities.regionsWithFive} regions with five cities; ${manifest.datasets.cities.regionsWithoutCities} without matching populated places.`);
