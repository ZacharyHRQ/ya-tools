(() => {
  const reduce =
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const hasAnime = Boolean(window.anime && typeof window.anime.animate === "function");
  const canAnimate = !reduce && hasAnime;

  if (canAnimate) {
    document.documentElement.classList.add("js-motion");
  }

  const wireInteractive = () => {
    // Stepping-stone bottom sheet (<dialog id="node-sheet">) works with or without motion.
    const sheet = document.getElementById("node-sheet");
    if (sheet && typeof sheet.showModal === "function") {
      const titleEl = document.getElementById("ns-title");
      const stageEl = document.getElementById("ns-stage");
      const privateEl = document.getElementById("ns-private");
      const verseWrap = document.getElementById("ns-verse-wrap");
      const verseEl = document.getElementById("ns-verse");
      const verseRefEl = document.getElementById("ns-verse-ref");
      const nextEl = document.getElementById("ns-next");
      const logEl = document.getElementById("ns-log");
      const areaEl = document.getElementById("ns-area");
      const closeBtn = document.getElementById("ns-close");

      document.querySelectorAll(".trail-node").forEach((btn) => {
        btn.addEventListener("click", () => {
          if (titleEl) titleEl.textContent = btn.dataset.areaName || "Category";
          if (stageEl) stageEl.textContent = btn.dataset.stage || "";
          if (privateEl) privateEl.hidden = btn.dataset.private !== "1";

          const vText = (btn.dataset.verse || "").trim();
          const vRef = (btn.dataset.verseRef || "").trim();
          if (verseWrap && verseEl && verseRefEl) {
            verseWrap.hidden = !vText;
            verseEl.textContent = vText;
            verseRefEl.textContent = vRef;
          }
          if (nextEl) nextEl.textContent = btn.dataset.next || "";
          if (logEl) {
            logEl.href = btn.dataset.logHref || "/log";
            const label = (btn.dataset.logLabel || "step").toLowerCase();
            logEl.textContent = `Log: ${btn.dataset.logLabel || "activity"}`;
            logEl.setAttribute("aria-label", `Log ${label} in ${btn.dataset.areaName || "category"}`);
          }
          if (areaEl) areaEl.href = btn.dataset.areaHref || "/";

          sheet.showModal();
          if (canAnimate) {
            window.anime.animate(sheet, {
              translateY: [22, 0],
              opacity: [0, 1],
              duration: 240,
              ease: "outCubic",
            });
          }
        });
      });

      if (closeBtn) {
        closeBtn.addEventListener("click", () => sheet.close());
      }
      sheet.addEventListener("click", (e) => {
        if (e.target === sheet) sheet.close();
      });
    }

    // Gentle verse recall toggle
    document.querySelectorAll(".verse-recall-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        const recalled = btn.getAttribute("aria-pressed") !== "true";
        btn.setAttribute("aria-pressed", recalled ? "true" : "false");
        btn.classList.toggle("is-recalled", recalled);
        btn.textContent = recalled ? "✓ Remembered today" : "I remembered it";
        if (canAnimate && recalled) {
          window.anime.animate(btn, {
            scale: [0.94, 1],
            ease: window.anime.spring({ bounce: 0.25, duration: 280 }),
          });
        }
      });
    });
  };

  const runAnimations = () => {
    if (!canAnimate) return;
    const { animate, stagger, spring, svg } = window.anime;

    const banners = document.querySelectorAll(".flash, .celebrate");
    if (banners.length) {
      animate(banners, {
        opacity: [0.01, 1],
        translateY: [-6, 0],
        duration: 300,
        ease: "outQuad",
      });
    }

    const sections = Array.from(
      document.querySelectorAll(
        ".app .story-hero, .app .action-hero, .app .overall, .app .engage-card, .app .auth-card, .app .focus, .app .card"
      )
    ).slice(0, 8);
    if (sections.length) {
      animate(sections, {
        opacity: [0.01, 1],
        translateY: [8, 0],
        duration: 360,
        delay: stagger(35),
        ease: "outQuad",
      });
    }

    const chapterFill = document.querySelectorAll(".chapter-fill");
    if (chapterFill.length) {
      animate(chapterFill, {
        scaleX: [0, 1],
        duration: 560,
        ease: "outQuart",
      });
    }

    const trailNodes = document.querySelectorAll(".trail-node");
    if (trailNodes.length) {
      animate(trailNodes, {
        scale: [0.84, 1],
        opacity: [0.2, 1],
        delay: stagger(40, { start: 80 }),
        ease: spring({ bounce: 0.16, duration: 400 }),
      });
    }

    const floatBadges = document.querySelectorAll(".trail-badge-float");
    if (floatBadges.length) {
      animate(floatBadges, {
        translateY: [-3, 2],
        alternate: true,
        loop: true,
        duration: 1500,
        ease: "inOutSine",
      });
    }

    const marks = document.querySelectorAll(
      ".road li.reached .rmark, .rhythm-slot.on .rhythm-dot"
    );
    if (marks.length) {
      animate(marks, {
        scale: [0.82, 1],
        opacity: [0.2, 1],
        delay: stagger(40, { start: 120 }),
        ease: spring({ bounce: 0.18, duration: 420 }),
      });
    }

    const badges = document.querySelectorAll(".badge-pill.earned");
    if (badges.length) {
      animate(badges, {
        scale: [0.9, 1],
        opacity: [0.2, 1],
        duration: 360,
        delay: stagger(35, { start: 120 }),
        ease: "outCubic",
      });
    }

    try {
      const rpoly = document.querySelectorAll(".radarchart .rpoly");
      if (rpoly.length && svg && typeof svg.createDrawable === "function") {
        animate(svg.createDrawable(rpoly), {
          draw: ["0 0", "0 1"],
          duration: 640,
          ease: "outCubic",
        });
      }
      const rdots = document.querySelectorAll(".radarchart .rdot-pt");
      if (rdots.length) {
        animate(rdots, {
          scale: [0.4, 1],
          opacity: [0, 1],
          duration: 320,
          delay: stagger(35, { start: 180 }),
          ease: "outQuad",
        });
      }

      const growth = document.querySelectorAll(".trendchart .growth");
      if (growth.length && svg && typeof svg.createDrawable === "function") {
        animate(svg.createDrawable(growth), {
          draw: ["0 0", "0 1"],
          duration: 580,
          ease: "outCubic",
        });
      }
    } catch {
      // Keep progressive enhancement resilient if SVG geometry is unavailable.
    }

    const fills = document.querySelectorAll(".engage-fill");
    if (fills.length) {
      fills.forEach((el) => {
        el.style.transformOrigin = "left center";
      });
      animate(fills, {
        scaleX: [0, 1],
        duration: 520,
        ease: "outQuart",
      });
    }

    document
      .querySelectorAll(
        "details.summary-item, details.area, .verse-daily details, .rhythm-card details, .story-trail-card details"
      )
      .forEach((details) => {
        details.addEventListener("toggle", () => {
          if (!details.open) return;
          const body = details.querySelector(
            ".summary-body, .pick, blockquote, .badge-grid, .grow-list"
          );
          if (!body) return;
          animate(body, {
            opacity: [0, 1],
            translateY: [-4, 0],
            duration: 240,
            ease: "outQuad",
          });
        });
      });

    document.addEventListener("pointerdown", (event) => {
      const target = event.target.closest(".pill, .choice-btn, label.check, .trail-node");
      if (!target) return;
      const animTarget = target.matches("label.check")
        ? target.querySelector(".box")
        : target;
      if (!animTarget || animTarget.disabled) return;
      animate(animTarget, {
        scale: [0.95, 1],
        ease: spring({ bounce: 0.2, duration: 240 }),
      });
    });
  };

  const boot = () => {
    wireInteractive();
    runAnimations();
  };

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", boot, { once: true });
  } else {
    boot();
  }
})();
