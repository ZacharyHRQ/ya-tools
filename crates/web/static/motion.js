(() => {
  const reduce =
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduce || !window.anime) return;

  const { animate, stagger, spring, svg } = window.anime;
  if (typeof animate !== "function") return;

  document.documentElement.classList.add("js-motion");

  const run = () => {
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
        ".app .action-hero, .app .overall, .app .engage-card, .app .auth-card, .app .focus, .app .card"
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
        "details.summary-item, details.area, .verse-daily details, .rhythm-card details"
      )
      .forEach((details) => {
        details.addEventListener("toggle", () => {
          if (!details.open) return;
          const body = details.querySelector(
            ".summary-body, .pick, blockquote, .badge-grid"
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
      const target = event.target.closest(".pill, .choice-btn, label.check");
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

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", run, { once: true });
  } else {
    run();
  }
})();
