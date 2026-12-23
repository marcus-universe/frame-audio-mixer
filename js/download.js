// Downloads page: step 1 picks what to install, step 2 shows its guide.
// The step lives in the URL hash (#frame, #pc), so Back and shared links work.
(function () {
  var main = document.querySelector("main.download");
  var chooser = document.getElementById("chooser");
  if (!main || !chooser) return;

  var guides = { frame: document.getElementById("guide-frame"), pc: document.getElementById("guide-pc") };
  var motionOk = !window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var current = null;

  function viewFromHash() {
    var hash = location.hash.replace("#", "");
    return guides[hash] ? hash : null;
  }

  function replay(el) {
    el.classList.remove("enter");
    void el.offsetWidth;
    el.classList.add("enter");
  }

  function render(view) {
    chooser.hidden = view !== null;
    Object.keys(guides).forEach(function (key) { guides[key].hidden = key !== view; });
  }

  function focusAfter(view, previous) {
    if (view) {
      var title = guides[view].querySelector("h1");
      if (title) title.focus({ preventScroll: true });
    } else if (previous) {
      var card = chooser.querySelector('.pick[data-pick="' + previous + '"]');
      if (card) card.focus({ preventScroll: true });
    }
  }

  function show(view, animate) {
    if (view === current) return;
    var previous = current;
    current = view;
    // The card that morphs is the one being opened, or the one being returned to.
    var morph = view || previous;
    var crossGuide = view && previous;

    function swap() {
      render(view);
      window.scrollTo(0, 0);
    }

    var canMorph = animate && motionOk && document.startViewTransition && !crossGuide;
    if (canMorph) {
      main.classList.add("vt-" + morph);
      var transition = document.startViewTransition(swap);
      transition.finished.finally(function () { main.classList.remove("vt-" + morph); });
      transition.updateCallbackDone.then(function () { focusAfter(view, previous); });
      return;
    }
    swap();
    if (animate && motionOk) replay(view ? guides[view] : chooser);
    focusAfter(view, previous);
  }

  function go(view) {
    var target = view ? "#" + view : location.pathname + location.search;
    if (view && current) {
      // Guide to guide: keep one history entry per visit to the chooser.
      history.replaceState(history.state, "", target);
    } else if (view ? location.hash !== target : location.hash) {
      history.pushState(view ? { famFromChooser: true } : null, "", target);
    }
    show(view, true);
  }

  document.querySelectorAll("[data-pick]").forEach(function (button) {
    button.addEventListener("click", function () { go(button.getAttribute("data-pick")); });
  });

  document.querySelectorAll("[data-back]").forEach(function (button) {
    button.addEventListener("click", function () {
      // Step back in history when we came from the chooser, so Back does not loop.
      if (history.state && history.state.famFromChooser) history.back();
      else go(null);
    });
  });

  window.addEventListener("popstate", function () { show(viewFromHash(), true); });
  window.addEventListener("hashchange", function () { show(viewFromHash(), true); });

  // Windows / Linux switch, preset from the visitor's system.
  var osButtons = document.querySelectorAll("[data-os]");
  function setOs(os) {
    osButtons.forEach(function (b) { b.setAttribute("aria-pressed", b.getAttribute("data-os") === os ? "true" : "false"); });
    document.querySelectorAll("[data-os-panel]").forEach(function (panel) {
      panel.hidden = panel.getAttribute("data-os-panel") !== os;
    });
  }
  osButtons.forEach(function (b) {
    b.addEventListener("click", function () { setOs(b.getAttribute("data-os")); });
  });
  var platform = ((navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "").toLowerCase();
  var isLinux = platform.indexOf("linux") >= 0 && !/android/i.test(navigator.userAgent);
  setOs(isLinux ? "linux" : "windows");

  // The setup button: the newest release's file, with its version number. The
  // link in the page already works without this; it leads to the same file.
  var setupLink = document.getElementById("setup-link");
  var setupFile = document.getElementById("setup-file");
  var setupVersion = document.getElementById("setup-version");
  var setup = null;
  var RELEASE = "https://api.github.com/repos/marcus-universe/frame-audio-mixer/releases/latest";

  function showSetup() {
    if (!setup || !setupLink) return;
    var lang = document.documentElement.lang === "zh-Hans" ? "sc" : document.documentElement.lang;
    var pack = window.FAM_I18N[lang] || window.FAM_I18N.en;
    setupLink.href = setup.url;
    setupFile.href = setup.url;
    setupFile.textContent = setup.name;
    setupVersion.textContent = pack.dl_version.replace("{v}", setup.version) + " · " + setup.size + " MB · ";
  }

  function readRelease(release) {
    var found = null;
    (release.assets || []).forEach(function (asset) {
      var match = /^frame-audio-link-setup-(\d+\.\d+\.\d+)-windows-x86_64\.exe$/.exec(asset.name);
      if (match) found = { name: asset.name, version: match[1], size: (asset.size / 1048576).toFixed(1), url: asset.browser_download_url };
    });
    return found;
  }

  function loadSetup() {
    try { setup = JSON.parse(sessionStorage.getItem("fam-setup")); } catch (e) {}
    if (setup) return showSetup();
    fetch(RELEASE, { headers: { Accept: "application/vnd.github+json" } })
      .then(function (answer) { return answer.ok ? answer.json() : null; })
      .then(function (release) {
        setup = release && readRelease(release);
        if (!setup) return;
        try { sessionStorage.setItem("fam-setup", JSON.stringify(setup)); } catch (e) {}
        showSetup();
      })
      .catch(function () {});
  }

  if (setupLink) {
    loadSetup();
    document.addEventListener("fam:lang", showSetup);
  }

  // Opening the page on #frame or #pc goes straight to that guide.
  current = null;
  var initial = viewFromHash();
  if (initial) {
    render(initial);
    current = initial;
  }
})();
