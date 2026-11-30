/* ==========================================================================
 * KELORIN / Documentation internationalization
 *
 * Purpose  : Load locale catalogs and apply page strings without a framework.
 * Scope    : Independent, general-purpose Kelorin development.
 *
 * © Orbis Elite, Inc.
 * ========================================================================== */

(function () {
  "use strict";

  var SUPPORTED = ["en", "id", "zh", "ja", "es", "fr", "de", "pt", "ko", "ar", "hi", "ru"];
  var select = document.getElementById("lang");
  var cache = Object.create(null);

  function detect() {
    var params = new URLSearchParams(window.location.search);
    var fromQuery = params.get("lang");
    if (fromQuery && SUPPORTED.indexOf(fromQuery) !== -1) return fromQuery;
    try {
      var stored = localStorage.getItem("kelorin.docs.lang");
      if (stored && SUPPORTED.indexOf(stored) !== -1) return stored;
    } catch (e) {}
    var nav = (navigator.language || "en").slice(0, 2).toLowerCase();
    return SUPPORTED.indexOf(nav) !== -1 ? nav : "en";
  }

  function apply(dict) {
    document.documentElement.lang = dict.lang || "en";
    document.documentElement.dir = dict.dir || "ltr";
    if (dict.title) document.title = dict.title;
    var nodes = document.querySelectorAll("[data-i18n]");
    for (var i = 0; i < nodes.length; i++) {
      var key = nodes[i].getAttribute("data-i18n");
      if (key && Object.prototype.hasOwnProperty.call(dict, key)) {
        nodes[i].textContent = dict[key];
      }
    }
  }

  function load(lang) {
    if (cache[lang]) {
      apply(cache[lang]);
      return Promise.resolve(cache[lang]);
    }
    return fetch("i18n/" + lang + ".json", { cache: "no-cache" })
      .then(function (response) {
        if (!response.ok) throw new Error("locale missing");
        return response.json();
      })
      .then(function (dict) {
        cache[lang] = dict;
        apply(dict);
        return dict;
      })
      .catch(function () {
        if (lang !== "en") return load("en");
      });
  }

  function setLang(lang) {
    if (SUPPORTED.indexOf(lang) === -1) lang = "en";
    if (select) select.value = lang;
    try { localStorage.setItem("kelorin.docs.lang", lang); } catch (e) {}
    var url = new URL(window.location.href);
    url.searchParams.set("lang", lang);
    window.history.replaceState({}, "", url);
    return load(lang);
  }

  var initial = detect();
  if (select) {
    select.value = initial;
    select.addEventListener("change", function () {
      setLang(select.value);
    });
  }
  setLang(initial);
})();
