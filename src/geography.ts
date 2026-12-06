import type { Feature, FeatureCollection, Geometry } from 'geojson';
export type Kind = 'countries' | 'regions' | 'cities';
export type Place = { kind: Kind; feature: Feature<Geometry>; name: string; country: string };
export function placeName(kind: Kind, p: Record<string, unknown>): string {
  return String(kind === 'regions' ? p.name_fr || p.name || p.name_en || 'Région' : p.NAME_FR || p.NAME || p.ADMIN || 'Lieu');
}
export function countryName(kind: Kind, p: Record<string, unknown>): string {
  return String(kind === 'regions' ? p.admin || '' : kind === 'cities' ? p.ADM0NAME || '' : p.CONTINENT || '');
}
export function buildIndex(data: Record<Kind, FeatureCollection>): Place[] {
  return (Object.keys(data) as Kind[]).flatMap(kind => data[kind].features.map(feature => ({ kind, feature, name: placeName(kind, feature.properties || {}), country: countryName(kind, feature.properties || {}) })));
}
export function normalized(value: string) { return value.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase(); }
export function searchPlaces(index: Place[], query: string): Place[] {
  const q = normalized(query.trim());
  if (q.length < 2) return [];
  return index.filter(p => normalized(p.name).includes(q) || normalized(p.country).includes(q) || ['name', 'name_en', 'parts', 'NAME', 'ADMIN'].some(key => normalized(String(p.feature.properties?.[key] || '')).includes(q))).sort((a, b) => {
    const rank = (p: Place) => normalized(p.name) === q ? 0 : normalized(p.name).startsWith(q) ? 1 : 2;
    return rank(a) - rank(b) || (a.kind === 'countries' ? -1 : b.kind === 'countries' ? 1 : 0) || a.name.localeCompare(b.name);
  }).slice(0, 30);
}
export function boundsOf(feature: Feature<Geometry>): [[number, number], [number, number]] | null {
  if (feature.geometry.type === 'GeometryCollection') return null;
  const points: number[][] = [];
  function visit(coords: unknown) {
    if (!Array.isArray(coords)) return;
    if (typeof coords[0] === 'number') points.push(coords as number[]);
    else coords.forEach(visit);
  }
  visit(feature.geometry.coordinates);
  if (!points.length) return null;
  return [[Math.min(...points.map(p => p[0])), Math.min(...points.map(p => p[1]))], [Math.max(...points.map(p => p[0])), Math.max(...points.map(p => p[1]))]];
}
