(() => {
  const reduce =
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const hasAnime = Boolean(window.anime && typeof window.anime.animate === "function");
  const canAnimate = !reduce && hasAnime;

  if (canAnimate) {
    document.documentElement.classList.add("js-motion");
  }

  const triggerGoldenBurst = (cx, cy) => {
    if (!canAnimate) return;
    try {
      let layer = document.querySelector(".burst-layer");
      if (!layer) {
        layer = document.createElement("div");
        layer.className = "burst-layer";
        layer.setAttribute("aria-hidden", "true");
        document.body.appendChild(layer);
      }
      const size = 88;
      const left = Math.max(4, Math.min(window.innerWidth - size - 4, cx - size / 2));
      const top = Math.max(4, Math.min(window.innerHeight - size - 4, cy - size / 2));
      const ns = "http://www.w3.org/2000/svg";
      const svgEl = document.createElementNS(ns, "svg");
      svgEl.setAttribute("viewBox", "0 0 88 88");
      svgEl.style.cssText = `position:fixed;left:${left}px;top:${top}px;width:${size}px;height:${size}px;pointer-events:none;overflow:visible;`;

      const sparks = [];
      for (let i = 0; i < 8; i++) {
        const angle = (Math.PI * 2 * i) / 8;
        const c = document.createElementNS(ns, "circle");
        c.setAttribute("cx", "44");
        c.setAttribute("cy", "44");
        c.setAttribute("r", i % 2 === 0 ? "3.2" : "2.2");
        c.setAttribute("fill", i % 2 === 0 ? "#fbbf24" : "#34d399");
        svgEl.appendChild(c);
        sparks.push({
          el: c,
          tx: Math.cos(angle) * (24 + (i % 2) * 8),
          ty: Math.sin(angle) * (24 + (i % 2) * 8),
        });
      }
      layer.appendChild(svgEl);

      sparks.forEach((s) => {
        window.anime.animate(s.el, {
          translateX: [0, s.tx],
          translateY: [0, s.ty],
          scale: [0.4, 1.15, 0],
          opacity: [1, 0],
          duration: 620,
          ease: "outCubic",
        });
      });
      setTimeout(() => svgEl.remove(), 700);
    } catch {
      // Decorative celebration effect; ignore DOM/timing failures.
    }
  };

  const buildCurve = (pts) => {
    if (pts.length < 2) return "";
    let d = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
    for (let i = 1; i < pts.length; i++) {
      const p0 = pts[i - 1];
      const p1 = pts[i];
      const midY = (p0.y + p1.y) / 2;
      d += ` C ${p0.x.toFixed(1)} ${midY.toFixed(1)}, ${p1.x.toFixed(1)} ${midY.toFixed(1)}, ${p1.x.toFixed(1)} ${p1.y.toFixed(1)}`;
    }
    return d;
  };

  const initWindingRoad = (animateRoad) => {
    const wrap = document.querySelector(".trail-canvas-wrap");
    const svgEl = wrap && wrap.querySelector(".trail-svg-road");
    const basePath = svgEl && svgEl.querySelector("#road-base-path");
    const curbPath = svgEl && svgEl.querySelector("#road-curb-path");
    const progPath = svgEl && svgEl.querySelector("#road-progress-path");
    const beacon = svgEl && svgEl.querySelector(".road-beacon");
    if (!wrap || !svgEl || !basePath || !progPath) return;

    const nodes = Array.from(wrap.querySelectorAll(".trail-node"));
    if (nodes.length < 2) return;

    const layout = () => {
      const wRect = wrap.getBoundingClientRect();
      if (!wRect.width || !wRect.height) return null;
      svgEl.setAttribute("viewBox", `0 0 ${wRect.width.toFixed(1)} ${wRect.height.toFixed(1)}`);

      const pts = nodes.map((btn) => {
        const r = btn.getBoundingClientRect();
        return {
          x: r.left + r.width / 2 - wRect.left,
          y: r.top + r.height / 2 - wRect.top,
          current: btn.classList.contains("is-current"),
          done: btn.classList.contains("is-done"),
        };
      });

      const fullD = buildCurve(pts);
      basePath.setAttribute("d", fullD);
      if (curbPath) curbPath.setAttribute("d", fullD);

      let targetIdx = pts.findIndex((p) => p.current);
      if (targetIdx === -1) {
        for (let i = pts.length - 1; i >= 0; i--) {
          if (pts[i].done) {
            targetIdx = i;
            break;
          }
        }
      }

      if (targetIdx >= 1) {
        progPath.setAttribute("d", buildCurve(pts.slice(0, targetIdx + 1)));
      } else {
        progPath.setAttribute("d", "");
      }

      if (beacon) {
        if (targetIdx >= 0) {
          beacon.hidden = false;
          beacon.setAttribute(
            "transform",
            `translate(${pts[targetIdx].x.toFixed(1)}, ${pts[targetIdx].y.toFixed(1)})`
          );
        } else {
          beacon.hidden = true;
        }
      }
      return { targetIdx };
    };

    const info = layout();
    if (animateRoad && canAnimate && info) {
      const { animate, svg } = window.anime;
      try {
        if (info.targetIdx >= 1 && svg && typeof svg.createDrawable === "function") {
          animate(svg.createDrawable(progPath), {
            draw: ["0 0", "0 1"],
            duration: 900,
            ease: "outCubic",
          });
          if (beacon && typeof svg.createMotionPath === "function") {
            beacon.removeAttribute("transform");
            const motion = svg.createMotionPath(progPath);
            if (motion) {
              animate(beacon, {
                translateX: motion.translateX,
                translateY: motion.translateY,
                duration: 1300,
                ease: "inOutCubic",
              });
            }
          }
        }
      } catch {
        layout();
      }
    }

    let resizeTimer = null;
    window.addEventListener("resize", () => {
      clearTimeout(resizeTimer);
      resizeTimer = setTimeout(layout, 120);
    });
  };

  const initStoryboardCanvas = () => {
    if (!canAnimate || typeof window.Two !== "function") return;
    const host = document.querySelector(".storyboard-canvas[data-scene]");
    if (!host) return;

    try {
      const w = host.clientWidth || 360;
      const h = host.clientHeight || 220;
      const scene = host.dataset.scene || "dawn";
      const two = new window.Two({
        type: window.Two.Types.canvas,
        width: w,
        height: h,
        autostart: true,
      }).appendTo(host);
      if (two.renderer && two.renderer.domElement) {
        two.renderer.domElement.style.width = "100%";
        two.renderer.domElement.style.height = "100%";
        two.renderer.domElement.style.display = "block";
      }

      const palette = {
        dawn: ["#fef3c7", "#fde68a", "#99f6e4"],
        stream: ["#e0f2fe", "#a7f3d0", "#fef3c7"],
        hill: ["#fed7aa", "#fef3c7", "#c7d2fe"],
        harvest: ["#fef08a", "#fde68a", "#bbf7d0"],
      }[scene] || ["#fef3c7", "#a7f3d0"];

      const clouds = [
        two.makeEllipse(w * 0.22, h * 0.2, 46, 12),
        two.makeEllipse(w * 0.65, h * 0.14, 58, 14),
      ];
      clouds.forEach((c, idx) => {
        c.fill = "rgba(255,255,255,0.12)";
        c.noStroke();
        c._vx = idx === 0 ? 0.16 : 0.11;
      });

      const motes = [];
      for (let i = 0; i < 16; i++) {
        const dot = two.makeCircle((w * ((i * 37) % 100)) / 100, (h * ((i * 53) % 100)) / 100, 1.4 + (i % 3) * 0.9);
        dot.fill = palette[i % palette.length];
        dot.noStroke();
        dot._baseX = dot.position.x;
        dot._phase = i * 0.65;
        dot._speedY = 0.12 + (i % 4) * 0.05;
        motes.push(dot);
      }

      let t = 0;
      two.bind("update", () => {
        t += 0.03;
        clouds.forEach((c) => {
          c.position.x += c._vx;
          if (c.position.x - 70 > two.width) c.position.x = -70;
        });
        motes.forEach((m) => {
          m.position.y -= m._speedY;
          m.position.x = m._baseX + Math.sin(t + m._phase) * 8;
          m.opacity = 0.22 + 0.45 * (0.5 + 0.5 * Math.sin(t * 1.4 + m._phase));
          if (m.position.y < -6) {
            m.position.y = two.height + 6;
          }
        });
      });

      if (typeof window.ResizeObserver === "function") {
        const ro = new ResizeObserver(() => {
          if (!host.clientWidth || !host.clientHeight) return;
          two.renderer.setSize(host.clientWidth, host.clientHeight);
        });
        ro.observe(host);
        return { two, ro };
      }
      return { two, ro: null };
      return { two, ro };
    } catch {
      return null;
      // Fallback cleanly to SVG/CSS gradient background if Canvas renderer is unavailable.
    }
  };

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
        });
      });

      if (closeBtn) {
        closeBtn.addEventListener("click", () => sheet.close());
      }
      if (!("closedBy" in HTMLDialogElement.prototype)) {
        const outside = (e, dlg) => {
          const r = dlg.getBoundingClientRect();
          return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
        };
        let pressedOutside = false;
        sheet.addEventListener("pointerdown", (e) => {
          pressedOutside = outside(e, sheet);
        });
        sheet.addEventListener("pointerup", (e) => {
          if (pressedOutside && outside(e, sheet)) sheet.close();
        });
      }
    }

    // Gentle verse recall toggle + subtle golden spark celebration
    document.querySelectorAll(".verse-recall-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        const recalled = btn.getAttribute("aria-pressed") !== "true";
        btn.setAttribute("aria-pressed", recalled ? "true" : "false");
        btn.classList.toggle("is-recalled", recalled);
        btn.textContent = recalled ? "✓ Remembered today" : "I remembered it";
        if (canAnimate && recalled) {
          const r = btn.getBoundingClientRect();
          triggerGoldenBurst(r.left + r.width / 2, r.top + r.height / 2);
          window.anime.animate(btn, {
            scale: [0.94, 1],
            ease: window.anime.spring({ bounce: 0.25, duration: 280 }),
          });
        }
      });
    });

    // Subtle celebration sparks on correct quiz choice
    document.addEventListener("click", (event) => {
      const btn = event.target.closest(".choice-btn.correct");
      if (!btn || !canAnimate) return;
      const r = btn.getBoundingClientRect();
      triggerGoldenBurst(r.left + r.width / 2, r.top + r.height / 2);
    });

    // Compute S-curve SVG highway before entrance animations alter scale
    initWindingRoad(true);
  };

  const runAnimations = () => {
    if (!canAnimate) return;
    const { animate, stagger, spring, svg } = window.anime;

    const canvasCtrl = initStoryboardCanvas();
    const ambientAnims = [];

    const sbRays = document.querySelectorAll(".sb-rays");
    if (sbRays.length) {
      ambientAnims.push(
        animate(sbRays, {
          rotate: 360,
          duration: 28000,
          loop: true,
          ease: "linear",
        })
      );
    }
    const sbSun = document.querySelectorAll(".sb-sun");
    if (sbSun.length) {
      ambientAnims.push(
        animate(sbSun, {
          scale: [1, 1.05],
          alternate: true,
          loop: true,
          duration: 2800,
          ease: "inOutSine",
        })
      );
    }

    const banners = document.querySelectorAll(".flash, .celebrate");
    if (banners.length) {
      animate(banners, {
        opacity: [0.01, 1],
        translateY: [-6, 0],
        duration: 300,
        ease: "outQuad",
      });
      const celeb = document.querySelector(".celebrate");
      if (celeb) {
        const r = celeb.getBoundingClientRect();
        setTimeout(() => triggerGoldenBurst(r.left + 32, r.top + 24), 220);
      }
    }

    const sections = Array.from(
      document.querySelectorAll(
        ".app .storyboard-stage, .app .action-hero, .app .overall, .app .engage-card, .app .auth-card, .app .focus, .app .card"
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
      ambientAnims.push(
        animate(floatBadges, {
          translateY: [-3, 2],
          alternate: true,
          loop: true,
          duration: 1500,
          ease: "inOutSine",
        })
      );
    }

    const motionBtn = document.getElementById("sb-motion-toggle");
    if (motionBtn && (canvasCtrl || ambientAnims.length)) {
      const storageKey = "bj-scene-paused";
      const applyPaused = (paused) => {
        if (canvasCtrl && canvasCtrl.two) {
          if (paused) canvasCtrl.two.pause();
          else canvasCtrl.two.play();
        }
        ambientAnims.forEach((anim) => {
          if (!anim) return;
          if (paused && typeof anim.pause === "function") anim.pause();
          else if (!paused && typeof anim.play === "function") anim.play();
        });
        motionBtn.textContent = paused ? "Play scene" : "Pause scene";
        try {
          window.sessionStorage.setItem(storageKey, paused ? "1" : "0");
        } catch {
          // Ignore storage unavailability in restricted contexts.
        }
      };

      let initialPaused = false;
      try {
        initialPaused = window.sessionStorage.getItem(storageKey) === "1";
      } catch {
        initialPaused = false;
      }
      motionBtn.hidden = false;
      applyPaused(initialPaused);
      motionBtn.addEventListener("click", () => {
        applyPaused(motionBtn.textContent === "Pause scene");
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
