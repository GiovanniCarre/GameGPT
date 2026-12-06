import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import ts from 'typescript';

const source = ts.transpile(readFileSync('src/geography.ts', 'utf8'), { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 });
const { buildIndex, searchPlaces, boundsOf } = await import(`data:text/javascript;base64,${Buffer.from(source).toString('base64')}`);
const data = Object.fromEntries(['countries', 'regions', 'cities'].map(k => [k, JSON.parse(readFileSync(`public/data/${k}.geojson`, 'utf8'))]));
const index = buildIndex(data);
test('real geographic datasets include countries, first-level subdivisions and cities', () => {
  assert.ok(data.countries.features.length > 190);
  assert.ok(data.regions.features.length > 1000 && data.regions.features.length < 2000);
  assert.ok(data.cities.features.length > 5000);
  assert.ok(!data.countries.features.some(f => f.properties.ADM0_A3 === 'ATA'));
  for (const collection of Object.values(data)) {
    assert.equal(new Set(collection.features.map(f => f.properties.id)).size, collection.features.length);
    for (const f of collection.features) assert.ok(f.geometry);
  }
  const playable = JSON.parse(readFileSync('public/data/playable-countries.json', 'utf8'));
  assert.equal(new Set(playable.map(c => c.code)).size, playable.length);
  for (const code of ['FRA','JPN','CUB','KAZ','ISR','PSX','KOS']) assert.ok(playable.some(c => c.code === code), `missing playable country ${code}`);
  for (const country of playable) assert.ok(data.countries.features.some(f => f.properties.id === country.feature_id && f.properties.ADM0_A3 === country.code));
});
test('French search finds accented names without requiring accents', () => {
  const france = searchPlaces(index, 'France');
  assert.equal(france[0].kind, 'countries');
  assert.equal(france[0].feature.properties.ADM0_A3, 'FRA');
  assert.ok(searchPlaces(index, 'ile-de-france').some(p => p.kind === 'regions'));
  assert.ok(searchPlaces(index, 'Paris').some(p => p.kind === 'cities' && p.country === 'France'));
  assert.ok(searchPlaces(index, 'Tokyo').some(p => p.kind === 'cities'));
  assert.ok(searchPlaces(index, 'California').some(p => p.kind === 'regions'));
});
test('bounding boxes and city coordinates remain geographically valid', () => {
  const paris = index.find(p => p.kind === 'cities' && p.name === 'Paris' && p.country === 'France');
  const box = boundsOf(paris.feature);
  assert.ok(box[0][0] > 2 && box[0][0] < 3);
  assert.ok(box[0][1] > 48 && box[0][1] < 49);
  const france = index.find(p => p.kind === 'countries' && p.feature.properties.ADM0_A3 === 'FRA');
  const bounds = boundsOf(france.feature);
  assert.ok(bounds[0][0] < bounds[1][0]);
  assert.ok(bounds[0][1] < bounds[1][1]);
});
test('province cities have valid parent regions and at most five ranked places', () => {
  const regions = new Map(data.regions.features.map(r => [r.properties.id, r]));
  const buckets = new Map();
  for (const city of data.cities.features) {
    const p = city.properties;
    if (p.REGION_RANK <= 0) continue;
    const region = regions.get(p.REGION_ID);
    assert.ok(region, `missing region for ${p.NAME}`);
    assert.equal(p.ADM0_A3, region.properties.adm0_a3);
    if (!buckets.has(p.REGION_ID)) buckets.set(p.REGION_ID, []);
    buckets.get(p.REGION_ID).push(city);
  }
  for (const cities of buckets.values()) {
    assert.ok(cities.length <= 5);
    assert.equal(new Set(cities.map(c => c.properties.NAME)).size, cities.length);
    const sorted = [...cities].sort((a,b) => a.properties.REGION_RANK - b.properties.REGION_RANK);
    for (let i = 1; i < sorted.length; i++) assert.ok(sorted[i - 1].properties.POP_MAX >= sorted[i].properties.POP_MAX);
  }
  const france = data.regions.features.filter(r => r.properties.adm0_a3 === 'FRA');
  assert.equal(france.length, 18);
  for (const region of france) assert.equal(buckets.get(region.properties.id)?.length, 5);
  const idf = france.find(r => r.properties.name === 'Île-de-France');
  assert.deepEqual(buckets.get(idf.properties.id).map(c => c.properties.NAME), ['Paris','Saint-Denis','Boulogne-Billancourt','Montreuil','Argenteuil']);
});
test('provinces are simplified per country and old region ids stay resolvable', () => {
  const ids = new Set(data.regions.features.map(r => r.properties.id));
  const perCountry = new Map();
  for (const r of data.regions.features) perCountry.set(r.properties.adm0_a3, (perCountry.get(r.properties.adm0_a3) || 0) + 1);
  assert.ok(Math.max(...perCountry.values()) <= 20);
  assert.ok(perCountry.get('GBR') <= 12);
  assert.ok(perCountry.get('SVN') <= 3 && perCountry.get('BEL') <= 3 && perCountry.get('LUX') === 1);
  assert.equal(perCountry.get('FRA'), 18);
  const { aliases, source_regions } = JSON.parse(readFileSync('public/data/region-aliases.json', 'utf8'));
  for (const [from, to] of Object.entries(aliases)) {
    assert.ok(!ids.has(Number(from)), `alias ${from} is still a province`);
    assert.ok(ids.has(to), `alias ${from} targets missing province ${to}`);
  }
  assert.equal(Object.keys(aliases).length + ids.size, source_regions);
  assert.ok(searchPlaces(index, 'Kent').some(p => p.kind === 'regions' && p.country === 'United Kingdom'));
});
