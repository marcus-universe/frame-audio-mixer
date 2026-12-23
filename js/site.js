(function () {
  var SITE = "https://frame-audio-mixer.marcus-universe.com/";
  var LANGS = ["en", "ja", "sc", "de", "fr", "es", "it"];
  var root = document.documentElement;

  // The install scripts are served by this site: /i (headset), /get-windows and /get-linux (PC).
  function installUrl(route) {
    if (location.protocol !== "http:" && location.protocol !== "https:") return SITE + route;
    return new URL(route, location.href).href;
  }

  // data-install names the target: "plain" / "autostart" / "uninstall" (headset, as before),
  // "windows" or "linux" (PC). data-uninstall, data-autostart and data-purge add options.
  function command(el) {
    var kind = el.getAttribute("data-install");
    var has = function (name) { return el.hasAttribute("data-" + name); };
    var uninstall = kind === "uninstall" || has("uninstall");
    var purge = uninstall && has("purge");

    if (kind === "windows") {
      var win = installUrl("get-windows");
      if (!uninstall) return "irm " + win + " | iex";
      return "iex \"& { $(irm " + win + ") } -Uninstall" + (purge ? " -Purge" : "") + "\"";
    }

    var args = [];
    if (uninstall) args.push("--uninstall");
    if (purge) args.push("--purge");
    if (!uninstall && (kind === "autostart" || has("autostart"))) args.push("--autostart");
    var url = installUrl(kind === "linux" ? "get-linux" : "i");
    return "curl -fsSL " + url + " | sh" + (args.length ? " -s -- " + args.join(" ") : "");
  }

  function fillCommands() {
    document.querySelectorAll("[data-install]").forEach(function (el) {
      el.textContent = command(el);
    });
  }

  // A checkbox with data-option="autostart" or "purge" and data-for="<code ids>" switches
  // that option on the listed commands.
  document.querySelectorAll("input[data-option]").forEach(function (box) {
    box.addEventListener("change", function () {
      var option = "data-" + box.getAttribute("data-option");
      box.getAttribute("data-for").split(" ").forEach(function (id) {
        var el = document.getElementById(id);
        if (!el) return;
        if (box.checked) el.setAttribute(option, "");
        else el.removeAttribute(option);
        el.textContent = command(el);
      });
    });
  });

  function langPack(code) {
    return window.FAM_I18N[code] || window.FAM_I18N.en;
  }

  // Noto Sans JP / SC are large; fetch their stylesheet only for ja / sc.
  var CJK_FONTS = { ja: "Noto+Sans+JP", sc: "Noto+Sans+SC" };
  var cjkLoaded = {};

  function loadCjkFont(code) {
    var family = CJK_FONTS[code];
    if (!family || cjkLoaded[code]) return;
    cjkLoaded[code] = true;
    var link = document.createElement("link");
    link.rel = "stylesheet";
    link.href = "https://fonts.googleapis.com/css2?family=" + family + ":wght@400;500&display=swap";
    document.head.appendChild(link);
  }

  function applyLang(code) {
    if (LANGS.indexOf(code) < 0) code = "en";
    loadCjkFont(code);
    var pack = langPack(code);
    root.lang = code === "sc" ? "zh-Hans" : code;
    document.querySelectorAll("[data-i18n]").forEach(function (el) {
      var key = el.getAttribute("data-i18n");
      if (pack[key]) el.textContent = pack[key];
    });
    document.querySelectorAll("[data-i18n-alt]").forEach(function (el) {
      var key = el.getAttribute("data-i18n-alt");
      if (pack[key]) el.alt = pack[key];
    });
    document.querySelectorAll("[data-i18n-aria]").forEach(function (el) {
      var key = el.getAttribute("data-i18n-aria");
      if (pack[key]) el.setAttribute("aria-label", pack[key]);
    });
    // The app's own pictures exist in English and German.
    document.querySelectorAll("img[data-shot]").forEach(function (img) {
      var base = "assets/docs/" + img.getAttribute("data-shot") + (code === "de" ? "-de" : "");
      if (img.getAttribute("data-full") === base + ".webp") return;
      img.setAttribute("data-full", base + ".webp");
      img.srcset = base + "-half.webp " + Math.round(img.getAttribute("width") / 2) + "w, " + base + ".webp " + img.getAttribute("width") + "w";
      img.src = base + "-half.webp";
    });
    var page = document.body.getAttribute("data-page");
    var pageTitle = page === "download" ? pack.dl_title : page === "imprint" ? pack.imprint_title : page === "docs" ? pack.docs_title : "";
    document.title = pageTitle ? pageTitle + " · Frame Audio Mixer" : pack.title;
    var select = document.getElementById("lang");
    if (select && select.value !== code) select.value = code;
    try { localStorage.setItem("fam-lang", code); } catch (e) {}
    document.dispatchEvent(new CustomEvent("fam:lang", { detail: code }));
  }

  // The mixer's themes. The colors are in css/themes.css, which the mixer writes.
  // The logo comes in two colors; `pink` picks the one that fits.
  var THEMES = [
    { id: "blue", label: "th_blue" },
    { id: "pink", label: "th_pink", pink: true },
    { id: "catppuccin", name: "Catppuccin", pink: true },
    { id: "nord", name: "Nord" },
    { id: "synthwave", name: "Synthwave", pink: true },
    { id: "matrix", name: "Matrix" },
    { id: "nightcall", name: "Nightcall", pink: true },
    { id: "dracula", name: "Dracula", pink: true },
    { id: "tokyo-night", name: "Tokyo Night" },
    { id: "monokai", name: "Monokai" },
    { id: "rose-pine", name: "Rosé Pine", pink: true }
  ];

  function applyTheme(id, mode) {
    var theme = THEMES.filter(function (item) { return item.id === id; })[0] || THEMES[0];
    mode = mode === "light" ? "light" : "dark";
    root.setAttribute("data-theme", theme.id);
    root.setAttribute("data-mode", mode);
    document.querySelectorAll("[data-logo]").forEach(function (img) {
      var kind = img.getAttribute("data-logo");
      var src = "assets/logo/logo_" + kind + "_" + (theme.pink ? "pink" : "blue") + ".svg";
      if (img.getAttribute("src") !== src) img.src = src;
    });
    document.querySelectorAll("[data-theme-set]").forEach(function (button) {
      var on = button.getAttribute("data-theme-set") === theme.id;
      button.setAttribute("aria-pressed", String(on));
      // The menu's tiles show the version that is chosen, dark or light.
      if (button.hasAttribute("data-theme")) button.setAttribute("data-mode", mode);
    });
    document.querySelectorAll("[data-mode-set]").forEach(function (button) {
      button.setAttribute("aria-pressed", String(button.getAttribute("data-mode-set") === mode));
    });
    var shot = document.querySelector(".theme-shot");
    if (shot) {
      var picture = "assets/themes/" + theme.id + "-" + mode + ".webp";
      if (shot.getAttribute("src") !== picture) shot.src = picture;
      shot.alt = "Frame Audio Mixer: " + (theme.name || langPack(root.lang === "zh-Hans" ? "sc" : root.lang)[theme.label]);
    }
    try {
      localStorage.setItem("fam-theme", theme.id);
      localStorage.setItem("fam-mode", mode);
    } catch (e) {}
  }

  // The theme menu of the header. Each tile carries its own theme, so it is drawn in that theme's colors.
  function buildThemeMenu() {
    var button = document.querySelector(".theme-button");
    if (!button) return;
    var menu = document.createElement("div");
    menu.id = "theme-menu";
    menu.className = "theme-menu";
    menu.setAttribute("popover", "auto");
    var modes = document.createElement("div");
    modes.className = "theme-mode";
    ["dark", "light"].forEach(function (mode) {
      var item = document.createElement("button");
      item.type = "button";
      item.setAttribute("data-mode-set", mode);
      item.setAttribute("data-i18n", "th_" + mode);
      modes.appendChild(item);
    });
    var list = document.createElement("div");
    list.className = "theme-list";
    THEMES.forEach(function (theme) {
      var item = document.createElement("button");
      item.type = "button";
      item.setAttribute("data-theme-set", theme.id);
      item.setAttribute("data-theme", theme.id);
      var bars = document.createElement("span");
      bars.className = "theme-bars";
      bars.setAttribute("aria-hidden", "true");
      bars.innerHTML = "<i></i><i></i><i></i>";
      var name = document.createElement("span");
      if (theme.name) name.textContent = theme.name;
      else name.setAttribute("data-i18n", theme.label);
      item.append(bars, name);
      list.appendChild(item);
    });
    menu.append(modes, list);
    button.after(menu);
  }

  document.addEventListener("click", function (event) {
    var button = event.target.closest("[data-theme-set], [data-mode-set]");
    if (!button) return;
    applyTheme(button.getAttribute("data-theme-set") || root.getAttribute("data-theme"), button.getAttribute("data-mode-set") || root.getAttribute("data-mode"));
  });

  // Another tab of this site changed the theme.
  window.addEventListener("storage", function (event) {
    if (event.key !== "fam-theme" && event.key !== "fam-mode") return;
    applyTheme(localStorage.getItem("fam-theme"), localStorage.getItem("fam-mode"));
  });

  function detectLang() {
    var stored = "";
    try { stored = localStorage.getItem("fam-lang") || ""; } catch (e) {}
    if (LANGS.indexOf(stored) >= 0) return stored;
    var nav = (navigator.language || "en").toLowerCase();
    if (nav.indexOf("ja") === 0) return "ja";
    if (nav.indexOf("zh") === 0) return "sc";
    if (nav.indexOf("de") === 0) return "de";
    if (nav.indexOf("fr") === 0) return "fr";
    if (nav.indexOf("es") === 0) return "es";
    if (nav.indexOf("it") === 0) return "it";
    return "en";
  }

  var select = document.getElementById("lang");
  if (select) {
    LANGS.forEach(function (code) {
      var option = document.createElement("option");
      option.value = code;
      option.textContent = langPack(code).lang_name;
      select.appendChild(option);
    });
    select.addEventListener("change", function () { applyLang(select.value); });
  }

  document.querySelectorAll("[data-copy]").forEach(function (button) {
    button.addEventListener("click", function () {
      var code = button.parentElement.querySelector("code");
      if (!code || !navigator.clipboard) return;
      navigator.clipboard.writeText(code.textContent).then(function () {
        var pack = langPack(root.lang === "zh-Hans" ? "sc" : root.lang);
        var previous = button.textContent;
        button.textContent = pack.copied || "Copied";
        window.setTimeout(function () { button.textContent = previous; }, 1600);
      });
    });
  });

  var lightbox = document.querySelector(".lightbox");
  var frame = lightbox && lightbox.querySelector(".lightbox-frame");
  var lightboxImg = frame && frame.querySelector("img");
  var scrim = lightbox && lightbox.querySelector(".lightbox-scrim");
  var controls = lightbox && lightbox.querySelector(".lightbox-ui");
  var shots = Array.prototype.slice.call(document.querySelectorAll(".gallery .shot img, .story .shot img"));
  var lightboxFrom = null;
  var layout = null;
  var index = 0;
  var phase = "idle";
  var ignoreClick = false;
  var swipeX = null;
  var motionOk = !window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var OPEN_MS = 680;
  var CLOSE_MS = 520;
  var SLIDE_MS = 540;
  var REST = "translate(0px, 0px) scale(1)";
  var EASE_OUT = "cubic-bezier(0.16, 1, 0.3, 1)";
  var EASE_IN_OUT = "cubic-bezier(0.4, 0, 0.2, 1)";

  // Full-size images load on demand: on hover/focus of a thumbnail, and for
  // all shots once the lightbox opens. The page itself only loads thumbnails.
  var warmed = {};

  function fullSrc(thumb) {
    return thumb.getAttribute("data-full") || thumb.currentSrc || thumb.src;
  }

  function warm(src) {
    if (!warmed[src]) {
      var pre = new Image();
      pre.decoding = "async";
      pre.src = src;
      warmed[src] = pre;
    }
    return warmed[src];
  }

  function warmAll() {
    shots.forEach(function (shot) { warm(fullSrc(shot)); });
  }

  // Show the already-loaded thumbnail at once, then swap in the full image.
  function showFull(img, thumb) {
    var full = fullSrc(thumb);
    var pre = warm(full);
    img.setAttribute("data-want", full);
    if (pre.complete && pre.naturalWidth) {
      img.src = full;
      return;
    }
    img.src = thumb.currentSrc || thumb.src;
    pre.addEventListener("load", function () {
      if (img.getAttribute("data-want") === full) img.src = full;
    }, { once: true });
  }

  function shotRatio(thumb) {
    return thumb ? thumb.getAttribute("width") / thumb.getAttribute("height") : 16 / 9;
  }

  function destRect() {
    var side = window.innerWidth < 720 ? 20 : 80;
    var top = 72;
    var bottom = 28;
    var maxW = Math.max(160, window.innerWidth - side * 2);
    var maxH = Math.max(90, window.innerHeight - top - bottom);
    var w = maxW;
    var ratio = shotRatio(shots[index]);
    var h = w / ratio;
    if (h > maxH) {
      h = maxH;
      w = h * ratio;
    }
    return {
      left: (window.innerWidth - w) / 2,
      top: top + (maxH - h) / 2,
      width: w,
      height: h
    };
  }

  function placeFrame(rect) {
    layout = rect;
    frame.style.left = rect.left + "px";
    frame.style.top = rect.top + "px";
    frame.style.width = rect.width + "px";
    frame.style.height = rect.height + "px";
  }

  function pose(visual) {
    var scale = layout.width > 0 ? visual.width / layout.width : 1;
    var dx = visual.left - layout.left;
    var dy = visual.top - layout.top;
    return { transform: "translate(" + dx + "px," + dy + "px) scale(" + scale + ")" };
  }

  function dropEffects(el) {
    if (!el) return;
    el.getAnimations().forEach(function (anim) { anim.cancel(); });
  }

  function play(el, from, to, duration, easing) {
    dropEffects(el);
    var gen = (el._famPlay || 0) + 1;
    el._famPlay = gen;
    Object.keys(from).forEach(function (key) { el.style[key] = from[key]; });
    void el.offsetWidth;
    var anim = el.animate([from, to], { duration: duration, easing: easing, fill: "both" });
    function commit() {
      if (el._famPlay !== gen) return;
      Object.keys(to).forEach(function (key) { el.style[key] = to[key]; });
      anim.cancel();
    }
    anim.onfinish = commit;
    return anim;
  }

  function fade(el, to, duration) {
    if (!el) return null;
    var from = Number(getComputedStyle(el).opacity);
    if (isNaN(from)) from = to;
    return play(el, { opacity: from }, { opacity: to }, duration, "ease-out");
  }

  function showShot(thumb) {
    if (!lightbox || !frame || !lightboxImg || lightbox.open) return;
    index = Math.max(0, shots.indexOf(thumb));
    lightboxFrom = thumb;
    showFull(lightboxImg, thumb);
    lightboxImg.alt = thumb.alt;
    warmAll();
    var from = thumb.getBoundingClientRect();
    lightbox.showModal();
    placeFrame(destRect());
    phase = "opening";
    if (!motionOk || from.width < 1) {
      frame.style.transform = "none";
      if (scrim) scrim.style.opacity = "1";
      if (controls) controls.style.opacity = "1";
      phase = "open";
      return;
    }
    var start = pose(from);
    var anim = play(frame, start, { transform: REST }, OPEN_MS, EASE_OUT);
    fade(scrim, 1, 480);
    fade(controls, 1, OPEN_MS);
    var commit = anim.onfinish;
    anim.onfinish = function (event) {
      if (commit) commit(event);
      if (phase === "opening") phase = "open";
    };
    window.setTimeout(function () {
      if (phase === "opening") phase = "open";
    }, OPEN_MS + 80);
  }

  function finishClose() {
    dropEffects(frame);
    dropEffects(scrim);
    dropEffects(controls);
    frame.style.transform = "";
    if (scrim) scrim.style.opacity = "";
    if (controls) controls.style.opacity = "";
    lightbox.close();
    phase = "idle";
  }

  function hideShot() {
    if (!lightbox || !lightbox.open || phase === "closing" || phase === "sliding") return;
    if (!motionOk || !lightboxFrom || !layout) {
      finishClose();
      return;
    }
    phase = "closing";
    var visual = frame.getBoundingClientRect();
    var back = pose(lightboxFrom.getBoundingClientRect());
    var anim = play(frame, pose(visual), back, CLOSE_MS, EASE_IN_OUT);
    fade(scrim, 0, 360);
    fade(controls, 0, 220);
    var finished = false;
    function done() {
      if (finished) return;
      finished = true;
      finishClose();
    }
    anim.onfinish = done;
    window.setTimeout(done, CLOSE_MS + 80);
  }

  function step(dir) {
    if (!lightbox || !lightbox.open || phase !== "open" || shots.length < 2) return;
    var next = (index + dir + shots.length) % shots.length;
    var thumb = shots[next];
    index = next;
    lightboxFrom = thumb;
    placeFrame(destRect());
    if (!motionOk) {
      showFull(lightboxImg, thumb);
      lightboxImg.alt = thumb.alt;
      return;
    }
    phase = "sliding";
    var incoming = document.createElement("img");
    incoming.alt = thumb.alt;
    showFull(incoming, thumb);
    frame.appendChild(incoming);
    var outTo = dir > 0 ? "-100%" : "100%";
    var inFrom = dir > 0 ? "100%" : "-100%";
    var settled = false;
    lightboxImg.animate([
      { transform: "translateX(0%)" },
      { transform: "translateX(" + outTo + ")" }
    ], { duration: SLIDE_MS, easing: EASE_IN_OUT, fill: "forwards" });
    var enter = incoming.animate([
      { transform: "translateX(" + inFrom + ")" },
      { transform: "translateX(0%)" }
    ], { duration: SLIDE_MS, easing: EASE_IN_OUT, fill: "forwards" });
    function settle() {
      if (settled) return;
      settled = true;
      showFull(lightboxImg, thumb);
      lightboxImg.alt = thumb.alt;
      dropEffects(lightboxImg);
      lightboxImg.style.opacity = "";
      lightboxImg.style.transform = "";
      incoming.remove();
      if (phase === "sliding") phase = "open";
    }
    enter.onfinish = settle;
    window.setTimeout(settle, SLIDE_MS + 80);
  }

  document.querySelectorAll(".gallery .shot, .story .shot").forEach(function (button) {
    function warmThis() {
      var img = button.querySelector("img");
      if (img) warm(fullSrc(img));
    }
    button.addEventListener("pointerenter", warmThis);
    button.addEventListener("focus", warmThis);
    button.addEventListener("click", function () {
      var img = button.querySelector("img");
      if (img) showShot(img);
    });
  });
  if (lightbox) {
    lightbox.addEventListener("click", function (event) {
      if (ignoreClick) {
        ignoreClick = false;
        return;
      }
      var stepBtn = event.target.closest("[data-lightbox-step]");
      if (stepBtn) {
        step(Number(stepBtn.getAttribute("data-lightbox-step")));
        return;
      }
      if (event.target.closest("[data-lightbox-close]") || event.target === scrim || event.target === frame || event.target.tagName === "IMG") hideShot();
    });
    lightbox.addEventListener("cancel", function (event) {
      event.preventDefault();
      hideShot();
    });
    lightbox.addEventListener("keydown", function (event) {
      if (event.key === "ArrowRight") {
        event.preventDefault();
        step(1);
      } else if (event.key === "ArrowLeft") {
        event.preventDefault();
        step(-1);
      }
    });
    frame.addEventListener("pointerdown", function (event) {
      if (event.button !== 0) return;
      swipeX = event.clientX;
    });
    frame.addEventListener("pointerup", function (event) {
      if (swipeX == null) return;
      var dx = event.clientX - swipeX;
      swipeX = null;
      if (Math.abs(dx) < 48) return;
      ignoreClick = true;
      step(dx < 0 ? 1 : -1);
    });
    window.addEventListener("resize", function () {
      if (!lightbox.open || phase !== "open") return;
      placeFrame(destRect());
    });
  }

  buildThemeMenu();
  applyLang(detectLang());
  // The script in the page's head has set both already, so nothing flashes.
  applyTheme(root.getAttribute("data-theme"), root.getAttribute("data-mode"));
  fillCommands();
})();
