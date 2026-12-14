// This sandbox can report its document height, but cannot read the dashboard.
(() => {
  const content = document.querySelector("main");
  const report = () => {
    const height = Math.ceil(content.getBoundingClientRect().height);
    parent.postMessage({type: "crayon-mail-frame-height", height}, "*");
  };
  new ResizeObserver(report).observe(content);
  report();
})();
