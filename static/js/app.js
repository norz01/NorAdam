/*
 * NorAdam — vanilla JS (dependency-free)
 * Theme toggle persisted in localStorage, email copy with M3 snackbar,
 * active filter-chip state sync after HTMX swaps.
 */
(function () {
  const THEME_KEY = "noradam:theme";
  const html = document.documentElement;
  const themeToggle = document.getElementById("md-theme-toggle");
  const themeIcon = document.getElementById("md-theme-icon");

  function getSystemTheme() {
    return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }

  function readStoredTheme() {
    try {
      return localStorage.getItem(THEME_KEY);
    } catch (_) {
      return null;
    }
  }

  function getEffectiveTheme() {
    const stored = readStoredTheme();
    if (stored === "dark" || stored === "light") return stored;
    return getSystemTheme();
  }

  function updateThemeIcon(theme) {
    if (!themeIcon) return;
    themeIcon.textContent = theme === "dark" ? "light_mode" : "dark_mode";
  }

  function applyTheme(theme) {
    if (theme === "dark" || theme === "light") {
      html.setAttribute("data-theme", theme);
    } else {
      html.removeAttribute("data-theme");
    }
    updateThemeIcon(getEffectiveTheme());
  }

  function toggleTheme() {
    const next = getEffectiveTheme() === "dark" ? "light" : "dark";
    try {
      localStorage.setItem(THEME_KEY, next);
    } catch (_) {
      // Ignore storage errors in private mode.
    }
    applyTheme(next);
  }

  applyTheme(readStoredTheme() || getSystemTheme());
  if (themeToggle) {
    themeToggle.addEventListener("click", toggleTheme);
  }

  // ---------- M3 Snackbar ----------
  let snackbarTimer = null;
  function showSnackbar(message) {
    const snackbar = document.getElementById("md-snackbar");
    const snackbarMsg = document.getElementById("md-snackbar-msg");
    if (!snackbar || !snackbarMsg) return;

    snackbarMsg.textContent = message;
    snackbar.classList.add("md-snackbar--show");
    if (snackbarTimer) clearTimeout(snackbarTimer);
    snackbarTimer = setTimeout(function () {
      snackbar.classList.remove("md-snackbar--show");
    }, 3500);
  }

  window.noradamShowSnackbar = showSnackbar;

  // ---------- 1-click Email Copy ----------
  function setupEmailCopy() {
    document.querySelectorAll("[data-copy-email]").forEach(function (el) {
      if (el.dataset.copyBound === "1") return;
      el.dataset.copyBound = "1";
      el.addEventListener("click", function (ev) {
        ev.preventDefault();
        const email = el.getAttribute("data-copy-email");
        const label = el.getAttribute("data-copy-msg") || "Email copied: " + email;
        if (!email) return;

        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(email).then(
            function () {
              showSnackbar(label);
            },
            function () {
              fallbackCopy(email, label);
            }
          );
        } else {
          fallbackCopy(email, label);
        }
      });
    });
  }

  function fallbackCopy(text, successMsg) {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.left = "-9999px";
    document.body.appendChild(ta);
    ta.select();
    try {
      document.execCommand("copy");
      showSnackbar(successMsg);
    } catch (_) {
      showSnackbar(text);
    }
    document.body.removeChild(ta);
  }

  // ---------- Active Filter Chip Sync ----------
  function setupChipClicks() {
    document.querySelectorAll("[data-chip-group] .md-chip").forEach(function (chip) {
      if (chip.dataset.chipBound === "1") return;
      chip.dataset.chipBound = "1";
      chip.addEventListener("click", function () {
        const group = chip.closest("[data-chip-group]");
        if (!group) return;
        group.querySelectorAll(".md-chip").forEach(function (c) {
          c.classList.remove("md-chip--selected");
          c.setAttribute("aria-pressed", "false");
        });
        chip.classList.add("md-chip--selected");
        chip.setAttribute("aria-pressed", "true");
      });
    });
  }

  function init() {
    setupEmailCopy();
    setupChipClicks();
  }

  document.addEventListener("htmx:afterSwap", init);
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
