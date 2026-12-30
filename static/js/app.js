/*
 * NorAdam — vanilla JS (dependency-free)
 * Theme toggle persisted in localStorage, email copy with M3 snackbar,
 * active filter-chip state sync after HTMX swaps, staggered M3 fade-in
 * reveals, and subtle Material-palette falling leaves canvas effect.
 */
(function () {
  const THEME_KEY = "noradam:theme";
  const LEAVES_KEY = "noradam:leaves";
  const html = document.documentElement;
  const themeToggle = document.getElementById("md-theme-toggle");
  const themeIcon = document.getElementById("md-theme-icon");
  const leavesToggle = document.getElementById("md-leaves-toggle");
  const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");

  // ---------- Theme toggle ----------
  function getSystemTheme() {
    return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }

  function readStored(key) {
    try {
      return localStorage.getItem(key);
    } catch (_) {
      return null;
    }
  }

  function writeStored(key, value) {
    try {
      localStorage.setItem(key, value);
    } catch (_) {
      // Ignore storage errors in private mode.
    }
  }

  function getEffectiveTheme() {
    const stored = readStored(THEME_KEY);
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
    writeStored(THEME_KEY, next);
    applyTheme(next);
  }

  applyTheme(readStored(THEME_KEY) || getSystemTheme());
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

  // ---------- Staggered M3 Fade-In Reveals ----------
  let revealObserver = null;

  function ensureRevealObserver() {
    if (revealObserver || !("IntersectionObserver" in window)) return;
    revealObserver = new IntersectionObserver(
      function (entries) {
        entries.forEach(function (entry) {
          if (entry.isIntersecting) {
            entry.target.classList.add("md-reveal--visible");
            revealObserver.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.08, rootMargin: "0px 0px -24px 0px" }
    );
  }

  function setupFadeInReveals(root) {
    if (prefersReducedMotion.matches) return;
    const scope = root && root.querySelectorAll ? root : document;
    const targets = scope.querySelectorAll(
      ".md-hero, .md-card, .md-section-header, .md-resume-header"
    );
    if (!targets.length) return;

    ensureRevealObserver();
    targets.forEach(function (el, index) {
      if (el.dataset.revealBound === "1") return;
      el.dataset.revealBound = "1";
      el.classList.add("md-reveal");
      el.style.setProperty("--reveal-delay", Math.min((index % 6) * 65, 325) + "ms");

      if (revealObserver) {
        revealObserver.observe(el);
      } else {
        el.classList.add("md-reveal--visible");
      }
    });
  }

  // ---------- Falling Leaves Effect (Canvas) ----------
  function setupFallingLeaves() {
    const canvas = document.getElementById("md-leaves-canvas");
    if (!canvas || prefersReducedMotion.matches) {
      if (leavesToggle) leavesToggle.style.display = "none";
      return;
    }

    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const LIGHT_PALETTE = ["#8B1E3F", "#B84A62", "#C97A4A", "#4E6D6F", "#A65A5A"];
    const DARK_PALETTE = ["#FFB4C5", "#E58DA1", "#D9A177", "#9CC7CD", "#C8AEB9"];

    let enabled = readStored(LEAVES_KEY) !== "off";
    let rafId = null;
    let width = 0;
    let height = 0;
    let leaves = [];

    function resize() {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = Math.floor(width * dpr);
      canvas.height = Math.floor(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    }

    function createLeaf(randomY) {
      const size = 9 + Math.random() * 11;
      return {
        x: Math.random() * width,
        y: randomY ? Math.random() * height : -size * 2,
        size: size,
        speedY: 0.45 + Math.random() * 0.85,
        swayAmp: 0.4 + Math.random() * 1.0,
        swayFreq: 0.008 + Math.random() * 0.014,
        phase: Math.random() * Math.PI * 2,
        angle: Math.random() * Math.PI * 2,
        spin: (Math.random() - 0.5) * 0.022,
        alpha: 0.22 + Math.random() * 0.22,
        colorIdx: Math.floor(Math.random() * LIGHT_PALETTE.length),
      };
    }

    function seedLeaves() {
      const count = width < 768 ? 10 : 18;
      leaves = [];
      for (let i = 0; i < count; i++) {
        leaves.push(createLeaf(true));
      }
    }

    function drawLeaf(leaf, color) {
      ctx.save();
      ctx.translate(leaf.x, leaf.y);
      ctx.rotate(leaf.angle);
      ctx.globalAlpha = leaf.alpha;
      ctx.fillStyle = color;

      const s = leaf.size;
      ctx.beginPath();
      ctx.moveTo(0, -s);
      ctx.bezierCurveTo(s * 0.72, -s * 0.45, s * 0.65, s * 0.5, 0, s);
      ctx.bezierCurveTo(-s * 0.65, s * 0.5, -s * 0.72, -s * 0.45, 0, -s);
      ctx.closePath();
      ctx.fill();

      // Subtle central leaf vein
      ctx.strokeStyle = color;
      ctx.globalAlpha = leaf.alpha * 0.8;
      ctx.lineWidth = 0.8;
      ctx.beginPath();
      ctx.moveTo(0, -s * 0.75);
      ctx.lineTo(0, s * 1.15);
      ctx.stroke();

      ctx.restore();
    }

    function tick() {
      if (!enabled || document.hidden) {
        rafId = null;
        return;
      }

      ctx.clearRect(0, 0, width, height);
      const palette = getEffectiveTheme() === "dark" ? DARK_PALETTE : LIGHT_PALETTE;

      for (let i = 0; i < leaves.length; i++) {
        const l = leaves[i];
        l.phase += l.swayFreq;
        l.y += l.speedY;
        l.x += Math.sin(l.phase) * l.swayAmp;
        l.angle += l.spin;

        if (l.y > height + l.size * 2) {
          leaves[i] = createLeaf(false);
        } else if (l.x < -l.size * 2) {
          l.x = width + l.size;
        } else if (l.x > width + l.size * 2) {
          l.x = -l.size;
        }

        drawLeaf(l, palette[l.colorIdx % palette.length]);
      }

      rafId = window.requestAnimationFrame(tick);
    }

    function syncLeavesUI() {
      canvas.classList.toggle("md-leaves-canvas--hidden", !enabled);
      if (leavesToggle) {
        leavesToggle.setAttribute("aria-pressed", enabled ? "true" : "false");
      }
      if (enabled && !rafId && !document.hidden) {
        rafId = window.requestAnimationFrame(tick);
      } else if (!enabled && rafId) {
        window.cancelAnimationFrame(rafId);
        rafId = null;
        ctx.clearRect(0, 0, width, height);
      }
    }

    resize();
    seedLeaves();
    syncLeavesUI();

    window.addEventListener("resize", function () {
      resize();
      if (leaves.length === 0) seedLeaves();
    });

    document.addEventListener("visibilitychange", function () {
      if (!document.hidden && enabled && !rafId) {
        rafId = window.requestAnimationFrame(tick);
      }
    });

    if (leavesToggle) {
      leavesToggle.addEventListener("click", function () {
        enabled = !enabled;
        writeStored(LEAVES_KEY, enabled ? "on" : "off");
        syncLeavesUI();
      });
    }
  }

  function init(root) {
    setupEmailCopy();
    setupChipClicks();
    setupFadeInReveals(root);
  }

  document.addEventListener("htmx:afterSwap", function (ev) {
    init(ev.target);
  });

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", function () {
      init(document);
      setupFallingLeaves();
    });
  } else {
    init(document);
    setupFallingLeaves();
  }
})();
