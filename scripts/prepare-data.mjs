import { mkdir, readFile, writeFile } from 'node:fs/promises';
import mapshaper from 'mapshaper';

// Natural Earth upstream. Keep a pinned release for reproducible geography.
const release = 'v5.1.2';
const base = `https://raw.githubusercontent.com/nvkelso/natural-earth-vector/${release}/geojson/`;
await mkdir('.cache', { recursive: true });
await mkdir('public/data', { recursive: true });
const files = {
  countries: 'ne_10m_admin_0_countries',
  regions: 'ne_10m_admin_1_states_provinces',
  cities: 'ne_10m_populated_places',
};
const keep = {
  countries: ['ADMIN', 'NAME', 'NAME_FR', 'ISO_A2', 'ISO_A3', 'ADM0_A3', 'CONTINENT', 'POP_EST', 'POP_YEAR', 'GDP_MD', 'GDP_YEAR', 'TYPE'],
  regions: ['name', 'name_fr', 'name_en', 'admin', 'adm0_a3', 'iso_a2', 'iso_3166_2', 'type', 'type_en', 'region', 'latitude', 'longitude'],
  cities: ['NAME', 'NAME_FR', 'ADM0NAME', 'ADM0_A3', 'ADM1NAME', 'POP_MAX', 'SCALERANK', 'FEATURECLA', 'LATITUDE', 'LONGITUDE'],
};
const manifest = { source: 'Natural Earth', release, license: 'Public domain', preparedAt: new Date().toISOString(), datasets: {} };
for (const [kind, name] of Object.entries(files)) {
  const path = `.cache/${name}.geojson`;
  let raw;
  try { raw = await readFile(path, 'utf8'); }
  catch {
    console.log(`Downloading ${name}…`);
    const response = await fetch(`${base}${name}.geojson`);
    if (!response.ok) throw new Error(`${response.status}: ${name}`);
    raw = await response.text();
    await writeFile(path, raw);
  }
  const geo = JSON.parse(raw);
  geo.features = geo.features.filter(f => kind !== 'countries' || f.properties.ADM0_A3 !== 'ATA');
  if (kind === 'regions') {
    // Natural Earth encodes French departments, with the modern region as a parent.
    // Dissolve departments so the region selector uses the 18 French regions.
    const france = { type: 'FeatureCollection', features: geo.features.filter(f => f.properties.adm0_a3 === 'FRA') };
    const dissolved = await mapshaper.applyCommands('-i input.geojson -dissolve region -o output.geojson', { 'input.geojson': JSON.stringify(france) });
    const merged = JSON.parse(dissolved['output.geojson'].toString());
    const codes = { 'Auvergne-Rhône-Alpes': 'ARA', 'Bourgogne-Franche-Comté': 'BFC', 'Bretagne': 'BRE', 'Centre-Val de Loire': 'CVL', 'Corse': 'COR', 'Grand Est': 'GES', 'Hauts-de-France': 'HDF', 'Île-de-France': 'IDF', 'Normandie': 'NOR', 'Nouvelle-Aquitaine': 'NAQ', 'Occitanie': 'OCC', 'Pays de la Loire': 'PDL', "Provence-Alpes-Côte-d'Azur": 'PAC', 'Guyane française': 'GF', 'Guadeloupe': 'GP', 'Martinique': 'MQ', 'Mayotte': 'YT', 'Réunion': 'RE' };
    for (const f of merged.features) {
      const name = f.properties.region;
      f.properties = { name, name_fr: name, name_en: name, region: name, admin: 'France', adm0_a3: 'FRA', iso_a2: 'FR', iso_3166_2: `FR-${codes[name] || name}`, type: 'Région', type_en: 'Region' };
    }
    geo.features = [...geo.features.filter(f => f.properties.adm0_a3 !== 'FRA'), ...merged.features];
  }
  geo.features.forEach((f, id) => {
    f.id = id;
    f.properties = Object.fromEntries(keep[kind].filter(k => f.properties[k] != null).map(k => [k, f.properties[k]]));
    f.properties.id = id;
  });
  const trimmed = JSON.stringify(geo);
  let output = trimmed;
  if (kind !== 'cities') {
    const result = await mapshaper.applyCommands('-i input.geojson -simplify weighted 12% keep-shapes -o output.geojson precision=0.0001', { 'input.geojson': trimmed });
    output = result['output.geojson'].toString();
  }
  await writeFile(`public/data/${kind}.geojson`, output);
  manifest.datasets[kind] = { count: geo.features.length, bytes: Buffer.byteLength(output), upstream: `${base}${name}.geojson` };
  console.log(`${kind}: ${geo.features.length} features, ${(Buffer.byteLength(output) / 1e6).toFixed(1)} MB`);
}
await writeFile('public/data/manifest.json', JSON.stringify(manifest, null, 2));
