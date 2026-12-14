export function autoScrollNearEdge(
  container: HTMLElement,
  clientY: number,
  margin = 36,
  step = 12,
) {
  const rect = container.getBoundingClientRect();
  if (clientY < rect.top + margin) {
    container.scrollTop -= step;
  } else if (clientY > rect.bottom - margin) {
    container.scrollTop += step;
  }
}