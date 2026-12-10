// Allège les frontières de la carte : garde environ la moitié des sommets des pays,
// provinces et zones. Les trois couches sont simplifiées ensemble (topologie partagée),
// donc les frontières communes restent identiques entre voisins et entre couches.
//
// Seules les géométries changent : propriétés, identifiants et ordre des entités sont conservés.
// Les fichiers d’origine sont copiés une fois dans .cache/full-borders/ ; le script repart
// toujours de cette copie, il peut donc être relancé sans dégrader davantage la carte.
//   node scripts/halve-borders.mjs [pourcentage gardé, 6 par défaut]
import { access, copyFile, mkdir, readFile, writeFile } from 'node:fs/promises';
import mapshaper from 'mapshaper';

// 6 % des points « simplifiables » ; les jonctions entre frontières étant toujours gardées,
// il reste environ 30 % des sommets au total.
const KEEP = Number(process.argv[2] ?? 6);
const LAYERS = ['countries', 'regions', 'zones'];
const backup = '.cache/full-borders';
await mkdir(backup, { recursive: true });
const exists = path => access(path).then(() => true, () => false);

// Sans copie détaillée, les fichiers publics ne servent de source que s’ils n’ont jamais été simplifiés :
// sinon on simplifierait une carte déjà allégée.
const previous = JSON.parse(await readFile('public/data/manifest.json', 'utf8'));
const missing = [];
for (const name of LAYERS) if (!(await exists(`${backup}/${name}.geojson`))) missing.push(name);
if (missing.length && previous.borders) {
  console.log(`Carte détaillée absente de ${backup} (${missing.join(', ')}) : frontières laissées telles quelles.`);
  process.exit(0);
}

const inputs = {}, sources = {};
for (const name of LAYERS) {
  const kept = `${backup}/${name}.geojson`;
  if (!(await exists(kept))) await copyFile(`public/data/${name}.geojson`, kept);
  const text = await readFile(kept, 'utf8');
  sources[name] = JSON.parse(text);
  // Seule la géométrie passe par mapshaper ; l’index permet de la rattacher à l’entité d’origine.
  inputs[`${name}.json`] = JSON.stringify({ type: 'FeatureCollection', features: sources[name].features.map((f, i) => ({ type: 'Feature', properties: { i }, geometry: f.geometry })) });
}

const files = LAYERS.map(n => `${n}.json`).join(' ');
const output = await mapshaper.applyCommands(
  `-i ${files} combine-files -simplify ${KEEP}% keep-shapes target=* -o format=geojson precision=0.0001 target=*`, inputs);

const manifest = JSON.parse(await readFile('public/data/manifest.json', 'utf8'));
for (const name of LAYERS) {
  const result = JSON.parse(output[`${name}.json`].toString());
  const geometries = new Map(result.features.map(f => [f.properties.i, f.geometry]));
  const features = sources[name].features.map((f, i) => ({ ...f, geometry: geometries.get(i) ?? f.geometry }));
  const text = name === 'regions'
    ? `{"type":"FeatureCollection", "features": [\n${features.map(f => JSON.stringify(f)).join(',\n')}\n]}`
    : JSON.stringify({ ...sources[name], features });
  await writeFile(`public/data/${name}.geojson`, text);
  const before = Buffer.byteLength(await readFile(`${backup}/${name}.geojson`));
  const after = Buffer.byteLength(text);
  if (manifest.datasets[name]) manifest.datasets[name].bytes = after;
  console.log(`${name}: ${(before / 1e6).toFixed(2)} Mo → ${(after / 1e6).toFixed(2)} Mo`);
}
manifest.borders = { keep: `${KEEP}%`, preparedAt: new Date().toISOString() };
await writeFile('public/data/manifest.json', JSON.stringify(manifest, null, 2));
