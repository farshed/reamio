(function () {
  if (window.top !== window) return;

  var TYPE_SELECTS = '#discover-filters select[name="type"], #libraryFilters select[name="selectedType"]';
  var STYLES =
    ".shell-type-select{display:none !important}" +
    ".shell-type-toggle{flex:0 0 auto;margin-right:1rem;padding-left:0 !important}" +
    ".shell-type-toggle li:last-child{margin-right:0}";
  var LOGO =
    "data:image/svg+xml," +
    encodeURIComponent(
      "<svg xmlns='http://www.w3.org/2000/svg' viewBox='132 132 760 760'>" +
        "<path fill='#ff6500' fill-rule='evenodd' transform='rotate(-10 512 512)' d='" +
        "M228 302H796Q850 302 850 356V434A74 74 0 0 0 850 582V660Q850 714 796 714H228Q174 714 174 660V582A74 74 0 0 0 174 434V356Q174 302 228 302Z" +
        "M446 382L648 499Q672 513 648 527L446 644Q422 658 422 630V396Q422 368 446 382Z'/></svg>"
    );
  var LOGO_STYLES =
    '#intro .pres img.logo,#topbar .logo img{content:url("' + LOGO + '")}' +
    '#addonsCatalog .content #top-bar .title{background-image:url("' + LOGO + '");background-size:36px;background-position:0 0}';
  var SLIDER = "#cc5100";
  var SLIDER_STYLES =
    "[type='range']::-webkit-slider-runnable-track,[type='range']:focus::-webkit-slider-runnable-track," +
    "[type='range']::-webkit-slider-thumb,#volumeControl #volumeSlider .scale-visual{background:" + SLIDER + "}" +
    "#volumeControl #volumeSlider .scale-visual.boosted{background-image:linear-gradient(0deg," + SLIDER + " 45%,#fffa00 55%,#f00 100%)}";
  var CURSOR_STYLES = "#board .board-container li .board-row.recent-board li .thumb:hover{cursor:pointer}";

  var WEB_UI_CHECK_DELAY = 10000;

  function getInjector() {
    var ng = window.angular;
    var injector = ng && document.body && ng.element(document.body).injector();
    return injector && injector.has("libraryItem") ? injector : null;
  }

  function treatReaddedItemsAsNew(injector) {
    var library = injector.get("libraryItem");
    var addToLibrary = library.addToLibrary;
    library.addToLibrary = function (item) {
      var existing = item && library.byIdAll[item._id];
      if (existing && existing.removed) {
        var now = new Date();
        existing.state.lastWatched = now;
        existing._ctime = now;
      }
      return addToLibrary.apply(this, arguments);
    };
  }

  function typeLabel(select, option) {
    var scope = window.angular.element(select).scope();
    if (scope && scope.translate && scope.plural) return scope.translate(scope.plural(option.value));
    return option.text;
  }

  function renderTypeToggle(toggle, select, container) {
    var options = Array.prototype.filter.call(select.options, function (option) {
      return option.value && option.value.charAt(0) !== "?";
    });
    var hidden = container.classList.contains("ng-hide");
    var signature =
      options.map(function (o) { return o.value + "=" + typeLabel(select, o); }).join(",") +
      "|" + select.value + "|" + hidden;
    if (toggle.dataset.signature === signature) return;
    toggle.dataset.signature = signature;

    toggle.style.display = hidden ? "none" : "";
    toggle.textContent = "";
    options.forEach(function (option) {
      var item = document.createElement("li");
      item.tabIndex = -1;
      item.dataset.value = option.value;
      item.textContent = typeLabel(select, option);
      if (option.value === select.value) item.classList.add("selected");
      toggle.appendChild(item);
    });
  }

  function syncTypeToggles() {
    document.querySelectorAll(TYPE_SELECTS).forEach(function (select) {
      var container = select.closest(".custom-select");
      if (!container) return;
      var toggle = container.nextElementSibling;
      if (!toggle || !toggle.classList.contains("shell-type-toggle")) {
        toggle = document.createElement("ul");
        toggle.className = "segments shell-type-toggle";
        toggle.addEventListener("click", function (event) {
          var item = event.target.closest("li[data-value]");
          if (!item || select.value === item.dataset.value) return;
          select.value = item.dataset.value;
          select.dispatchEvent(new Event("change", { bubbles: true }));
        });
        container.parentNode.insertBefore(toggle, container.nextSibling);
        container.classList.add("shell-type-select");
      }
      renderTypeToggle(toggle, select, container);
    });
  }

  function useTypeToggles(injector) {
    var style = document.createElement("style");
    style.textContent = STYLES;
    document.head.appendChild(style);

    var scheduled = false;
    injector.get("$rootScope").$watch(function () {
      if (scheduled) return;
      scheduled = true;
      setTimeout(function () {
        scheduled = false;
        syncTypeToggles();
      }, 0);
    });
  }

  var tweaks = [treatReaddedItemsAsNew, useTypeToggles];

  function toHsl(r, g, b) {
    r /= 255;
    g /= 255;
    b /= 255;
    var max = Math.max(r, g, b);
    var min = Math.min(r, g, b);
    var l = (max + min) / 2;
    var d = max - min;
    if (!d) return [0, 0, l];
    var s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    var h = max === r ? (g - b) / d + (g < b ? 6 : 0) : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
    return [h * 60, s, l];
  }

  function toRgb(h, s, l) {
    var a = s * Math.min(l, 1 - l);
    return [0, 8, 4].map(function (n) {
      var k = (n + h / 30) % 12;
      return Math.round(255 * (l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1))));
    });
  }

  var PURPLE = toHsl(0x7b, 0x5b, 0xf5);
  var ORANGE_RGB = [0xff, 0x65, 0x00];
  var ORANGE = toHsl(ORANGE_RGB[0], ORANGE_RGB[1], ORANGE_RGB[2]);
  var SELECTED_BLUE = [0x12, 0x45, 0xa6];
  var NEUTRAL_HUE = 240;
  var NEUTRAL_SATURATION = 0.13;
  var MIN_ACCENT_SATURATION = 0.75;

  function retint(r, g, b) {
    if (r === SELECTED_BLUE[0] && g === SELECTED_BLUE[1] && b === SELECTED_BLUE[2]) return ORANGE_RGB;
    var hsl = toHsl(r, g, b);
    if (hsl[0] < 235 || hsl[0] > 295 || hsl[1] < 0.15) return null;
    if (hsl[2] < 0.25) return toRgb(NEUTRAL_HUE, Math.min(hsl[1], NEUTRAL_SATURATION), hsl[2]);
    return toRgb(
      ORANGE[0],
      Math.max(MIN_ACCENT_SATURATION, Math.min(1, (hsl[1] * ORANGE[1]) / PURPLE[1])),
      Math.min(1, (hsl[2] * ORANGE[2]) / PURPLE[2])
    );
  }

  function retintValue(value) {
    return value.replace(/rgba?\(([^)]+)\)|#([0-9a-f]{6}|[0-9a-f]{3})\b/gi, function (match, channels, hex) {
      var parts;
      if (channels) {
        parts = channels.split(",").map(function (part) { return part.trim(); });
      } else {
        if (hex.length === 3) hex = hex.replace(/./g, "$&$&");
        parts = [0, 2, 4].map(function (i) { return parseInt(hex.slice(i, i + 2), 16); });
      }
      var rgb = retint(+parts[0], +parts[1], +parts[2]);
      if (!rgb) return match;
      return parts.length > 3 ? "rgba(" + rgb.join(", ") + ", " + parts[3] + ")" : "rgb(" + rgb.join(", ") + ")";
    });
  }

  function retintRules(rules) {
    Array.prototype.forEach.call(rules, function (rule) {
      if (rule.cssRules) retintRules(rule.cssRules);
      var style = rule.style;
      if (!style) return;
      for (var i = 0; i < style.length; i++) {
        var value = style.getPropertyValue(style[i]);
        var next = retintValue(value);
        if (next !== value) style.setProperty(style[i], next, style.getPropertyPriority(style[i]));
      }
    });
  }

  function retintSheet(element) {
    try {
      retintRules(element.sheet.cssRules);
    } catch (err) {
      console.error("[shell] could not recolour " + (element.href || "an inline stylesheet"), err);
    }
  }

  function useOrangeTheme() {
    document.querySelectorAll('link[rel="stylesheet"], style').forEach(function (element) {
      if (element.sheet) retintSheet(element);
      else element.addEventListener("load", function () { retintSheet(element); });
    });
  }

  function useOwnStyles() {
    var style = document.createElement("style");
    style.textContent = LOGO_STYLES + SLIDER_STYLES + CURSOR_STYLES;
    document.head.appendChild(style);
  }

  function resumeOnPosterClick() {
    window.addEventListener(
      "click",
      function (event) {
        var target = event.target;
        var poster = target.closest && target.closest(".recent-board li.resume");
        if (!poster || target.closest(".close, .play")) return;
        var play = poster.querySelector(".play");
        if (!play) return;
        event.preventDefault();
        event.stopPropagation();
        play.click();
      },
      true
    );
  }

  function shortHash(text) {
    return crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)).then(function (hash) {
      return Array.prototype.map
        .call(new Uint8Array(hash).slice(0, 8), function (byte) {
          return byte.toString(16).padStart(2, "0");
        })
        .join("");
    });
  }

  function prefetch(base, html) {
    var assets = (html.match(/(?:src|href)="[^"]+\.(?:js|css)(?:\?[^"]*)?"/g) || []).map(function (attr) {
      return new URL(attr.slice(attr.indexOf('"') + 1, -1), location.origin + base).href;
    });
    return Promise.all(
      [base].concat(assets).map(function (url) {
        return fetch(url).then(function (res) {
          if (!res.ok) throw new Error(url + " returned " + res.status);
        });
      })
    );
  }

  function checkForNewWebUi() {
    var match = location.pathname.match(/^\/proxy\/([^/]+)(\/.*)$/);
    if (!match) return;
    var opts = new URLSearchParams(decodeURIComponent(match[1]));
    var current = opts.get("v");
    if (!current || !opts.get("d")) return;
    fetch("/proxy/d=" + encodeURIComponent(opts.get("d")) + match[2], { cache: "no-store" })
      .then(function (res) {
        if (!res.ok) throw new Error("the web UI returned " + res.status);
        return res.text();
      })
      .then(function (html) {
        return shortHash(html).then(function (version) {
          var broken = !getInjector();
          if (version === current && !broken) return;
          if (version === current) version += "." + Date.now().toString(36);
          var base = "/proxy/" + match[1].replace(/(^|&)v=[^&]*/, "$1v=" + version) + match[2];
          return prefetch(base, html).then(function () {
            return window.__TAURI_INTERNALS__.invoke("shell_event", {
              ev: "shell-web-ui-version",
              args: { version: version, reload: broken },
            });
          });
        });
      })
      .catch(function (err) {
        console.warn("[shell] could not check for a new web UI", err);
      });
  }

  resumeOnPosterClick();

  document.addEventListener("DOMContentLoaded", function () {
    useOrangeTheme();
    useOwnStyles();
  });

  window.addEventListener("load", function () {
    setTimeout(checkForNewWebUi, WEB_UI_CHECK_DELAY);
    var attempts = 0;
    (function attempt() {
      var injector = getInjector();
      if (!injector) {
        if (++attempts < 50) setTimeout(attempt, 200);
        return;
      }
      tweaks.forEach(function (tweak) {
        try {
          tweak(injector);
        } catch (err) {
          console.error("[shell] web UI tweak failed: " + tweak.name, err);
        }
      });
    })();
  });
})();
