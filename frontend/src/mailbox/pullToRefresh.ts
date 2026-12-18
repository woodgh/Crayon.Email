// Only claim a downward, single-finger drag that started at the top of the list.
export function pullToRefresh(node: HTMLElement, refresh: () => Promise<void> | undefined) {
  const threshold = 64;
  let start: { x: number; y: number } | undefined;
  let armed = false;
  let refreshing = false;

  function reset() {
    start = undefined;
    armed = false;
    delete node.dataset.pullReady;
  }

  function begin(event: TouchEvent) {
    reset();
    if (refreshing || node.scrollTop > 0 || event.touches.length !== 1) return;
    const touch = event.touches[0];
    start = { x: touch.clientX, y: touch.clientY };
  }

  function move(event: TouchEvent) {
    if (!start) return;
    const touch = event.touches[0];
    const dy = touch.clientY - start.y;
    const dx = Math.abs(touch.clientX - start.x);
    if (Math.max(Math.abs(dy), dx) < 4) return;
    if (event.touches.length !== 1 || dy <= dx || node.scrollTop > 0 || !event.cancelable) {
      reset();
      return;
    }
    event.preventDefault();
    armed = dy >= threshold;
    node.toggleAttribute("data-pull-ready", armed);
  }

  async function end() {
    const trigger = armed;
    reset();
    if (!trigger || refreshing) return;
    refreshing = true;
    try { await refresh(); } finally { refreshing = false; }
  }

  node.addEventListener("touchstart", begin, { passive: true });
  node.addEventListener("touchmove", move, { passive: false });
  node.addEventListener("touchend", end);
  node.addEventListener("touchcancel", reset);
  return { destroy() {
    node.removeEventListener("touchstart", begin);
    node.removeEventListener("touchmove", move);
    node.removeEventListener("touchend", end);
    node.removeEventListener("touchcancel", reset);
  } };
}
