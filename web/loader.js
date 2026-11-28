// Trunk's initializer (the data-initializer in index.html): the loading screen's progress bar.
// Trunk counts unpacked bytes against the wasm's size, so the share is right whatever the server
// compresses. The megabytes shown are that share of the gzipped size (version.js), what a server
// with gzip_static sends.
const $ = id => document.getElementById(id);
// The loading screen's words (index.html), English without them.
const t = key => (window.SM89_T ? window.SM89_T(key) : key.toUpperCase());
const mb = bytes => (bytes / 1048576).toFixed(1);
const wire = (bytes, total) => (window.SM89_WASM_GZ ? (bytes / total) * window.SM89_WASM_GZ : bytes);

// The game downloads once the player chose to play in the browser (index.html): Trunk's script
// imports this module, so it waits here before it fetches the wasm.
await window.SM89_PLAY;

// The game's log layer (Bevy's, tracing-wasm) puts every trace span on the browser's performance
// timeline, a mark and a measure each, a few hundred a frame: the browser keeps them all (megabytes
// a second, gigabytes after some minutes) and each costs a little. Nothing reads them: they go
// nowhere (`?timeline` keeps them, for the browser's performance panel).
if (!new URLSearchParams(location.search).has("timeline")) {
  performance.mark = () => {};
  performance.measure = () => {};
}

export default function loader() {
  return {
    onStart() {
      $("phase").textContent = t("downloading");
    },
    onProgress({ current, total }) {
      const pct = Math.min(100, Math.floor((current / total) * 100));
      $("fill").style.width = `${pct}%`;
      $("bar").setAttribute("aria-valuenow", pct);
      $("pct").textContent = `${pct}%`;
      $("bytes").textContent = `${mb(wire(current, total))} / ${mb(wire(total, total))} MB`;
      // Downloaded: the browser compiles the wasm, which takes a while.
      if (current >= total) {
        $("phase").textContent = t("starting");
        $("bar").classList.add("busy");
      }
    },
    onComplete() {},
    onSuccess() {},
    onFailure(error) {
      // Trunk still sends TrunkApplicationStarted: index.html keeps this screen up.
      $("status").dataset.failed = "";
      $("phase").textContent = t("failed");
      $("bar").classList.remove("busy");
      $("bar").classList.add("failed");
      $("bytes").textContent = String(error);
    },
  };
}
