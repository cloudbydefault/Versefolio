/** Approximate ground distance across map width at equator for equirectangular 920px world width. */
export function scaleBarLabel(scale: number, centerLat: number, viewWidthPx: number): string {
  const worldKm = 40075;
  const latRad = (centerLat * Math.PI) / 180;
  const kmPerPx = (worldKm * Math.cos(latRad)) / viewWidthPx / scale;
  const barPx = 96;
  const dist = kmPerPx * barPx;
  if (dist >= 1000) return `${Math.round(dist / 100) * 100} km`;
  if (dist >= 100) return `${Math.round(dist / 50) * 50} km`;
  return `${Math.max(10, Math.round(dist / 10) * 10)} km`;
}