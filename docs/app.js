(() => {
  const SKINS = {
    "windows-fluent": { bg: "#0D0F14", surface: "#161922", elevated: "#1F2430", accent: "#4CC2FF", strong: "#0078D4", border: "#2A3140" },
    "midnight-obsidian": { bg: "#050609", surface: "#0E1016", elevated: "#171A24", accent: "#9D7BFF", strong: "#6D4AFF", border: "#232836" },
    "arctic-slate": { bg: "#11161C", surface: "#19212A", elevated: "#222D3A", accent: "#3FE0C5", strong: "#0FA38A", border: "#2D3B4B" },
    "cinema-amber": { bg: "#0E0C0B", surface: "#181412", elevated: "#241E1A", accent: "#FFB547", strong: "#D97706", border: "#362C26" },
  };

  const EQ_PRESETS = {
    flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    cinema: [4, 3.5, 2, 0.5, -0.5, 0, 1.5, 3, 3.5, 2.5],
    voice: [-2, -1.5, -0.5, 2, 4.5, 5, 3.5, 1.5, 0, -1],
    bass: [6, 5.5, 4.5, 2.5, 0.5, 0, 0, 0.5, 1, 1],
  };
  const EQ_LABELS = ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];

  const CUES = [
    { pt: "Bem-vindo ao CineSub AI — legendas neurais locais em tempo real.", en: "Welcome to CineSub AI — local neural subtitles in real time." },
    { pt: "Hardware detectado automaticamente com modelos Whisper quantizados.", en: "Hardware detected automatically with quantized Whisper models." },
    { pt: "Exporte legendas .SRT sincronizadas direto ao lado do episódio.", en: "Export synchronized .SRT sidecars right next to the episode." },
  ];

  // PNG sprite hover/press feedback
  document.querySelectorAll(".png-btn").forEach((btn) => {
    const img = btn.querySelector("img[data-icon]");
    if (!img) return;
    const syncState = (state) => {
      const icon = img.dataset.icon;
      img.src = `assets/${icon}_${state}.png`;
    };
    btn.addEventListener("pointerenter", () => syncState(btn.classList.contains("active") ? "active" : "hover"));
    btn.addEventListener("pointerleave", () => syncState(btn.classList.contains("active") ? "active" : "normal"));
    btn.addEventListener("pointerdown", () => syncState("pressed"));
    btn.addEventListener("pointerup", () => syncState(btn.classList.contains("active") ? "active" : "hover"));
  });

  // Play/Pause toggle
  const playToggle = document.getElementById("playToggle");
  let playing = false;
  playToggle?.addEventListener("click", () => {
    playing = !playing;
    const img = playToggle.querySelector("img");
    if (img) {
      img.dataset.icon = playing ? "pause" : "play";
      img.src = `assets/${img.dataset.icon}_${playing ? "active" : "normal"}.png`;
    }
    playToggle.classList.toggle("active", playing);
  });

  // Accessible tabs with keyboard support
  const tabs = Array.from(document.querySelectorAll("[role='tab']"));
  const panels = Array.from(document.querySelectorAll("[role='tabpanel']"));
  const activateTab = (target) => {
    tabs.forEach((t) => {
      const active = t === target;
      t.setAttribute("aria-selected", String(active));
      t.classList.toggle("active", active);
      const img = t.querySelector("img[data-icon]");
      if (img) img.src = `assets/${img.dataset.icon}_${active ? "active" : "normal"}.png`;
    });
    panels.forEach((p) => {
      p.hidden = p.id !== `panel-${target.dataset.tab}`;
    });
  };
  tabs.forEach((t, idx) => {
    t.addEventListener("click", () => activateTab(t));
    t.addEventListener("keydown", (e) => {
      if (e.key === "ArrowRight") activateTab(tabs[(idx + 1) % tabs.length]);
      if (e.key === "ArrowLeft") activateTab(tabs[(idx - 1 + tabs.length) % tabs.length]);
    });
  });

  // EQ bars
  const eqWrap = document.getElementById("eqBars");
  const renderEq = (vals) => {
    if (!eqWrap) return;
    eqWrap.innerHTML = vals
      .map((v, i) => {
        const pct = Math.round(((v + 12) / 24) * 86) + 10;
        return `<div class="eq-col"><div class="eq-bar" style="height:${pct}%"></div><span>${EQ_LABELS[i]}</span></div>`;
      })
      .join("");
  };
  renderEq(EQ_PRESETS.cinema);
  document.querySelectorAll("[data-preset]").forEach((chip) => {
    chip.addEventListener("click", () => {
      document.querySelectorAll("[data-preset]").forEach((c) => c.classList.remove("active"));
      chip.classList.add("active");
      renderEq(EQ_PRESETS[chip.dataset.preset] || EQ_PRESETS.flat);
    });
  });

  // Live Skin Switcher
  document.querySelectorAll("[data-skin]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const s = SKINS[btn.dataset.skin];
      if (!s) return;
      document.querySelectorAll("[data-skin]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      const r = document.documentElement.style;
      r.setProperty("--bg", s.bg);
      r.setProperty("--surface", s.surface);
      r.setProperty("--elevated", s.elevated);
      r.setProperty("--accent", s.accent);
      r.setProperty("--accent-strong", s.strong);
      r.setProperty("--border", s.border);
      const toast = document.getElementById("mpToast");
      if (toast) toast.textContent = `Skin aplicada: ${btn.textContent}`;
    });
  });

  // Dual subtitle preview toggle & cycle
  let cueIdx = 0;
  const dualToggle = document.getElementById("dualToggle");
  const subPt = document.getElementById("mpSubPt");
  const subEn = document.getElementById("mpSubEn");
  const syncCue = () => {
    if (!subPt || !subEn) return;
    subPt.textContent = CUES[cueIdx].pt;
    subEn.textContent = CUES[cueIdx].en;
    subEn.style.display = dualToggle?.checked ? "block" : "none";
  };
  dualToggle?.addEventListener("change", syncCue);
  document.getElementById("cycleSubBtn")?.addEventListener("click", () => {
    cueIdx = (cueIdx + 1) % CUES.length;
    syncCue();
  });

  // Seekbar time format
  const seek = document.getElementById("mpSeek");
  const curTime = document.getElementById("mpTimeCur");
  seek?.addEventListener("input", () => {
    const s = Number(seek.value);
    const m = String(Math.floor(s / 60)).padStart(2, "0");
    const r = String(s % 60).padStart(2, "0");
    if (curTime) curTime.textContent = `${m}:${r}`;
  });

  // Hardware simulator
  const ramRange = document.getElementById("ramRange");
  const cpuRange = document.getElementById("cpuRange");
  const gpuCheck = document.getElementById("gpuCheck");
  const updateSim = () => {
    const ram = Number(ramRange?.value || 16);
    const cpu = Number(cpuRange?.value || 8);
    const gpu = Boolean(gpuCheck?.checked);
    document.getElementById("ramVal").textContent = `${ram} GB`;
    document.getElementById("cpuVal").textContent = `${cpu}`;
    let tier, whisper, trans, note;
    if (gpu && ram >= 16) {
      tier = "Ultra (GPU + LLM Quantizado)";
      whisper = "large-v3-turbo (q5_0) — 547 MB";
      trans = "TranslateGemma-4B (Q4_K_M wgpu) — 2.4 GB";
      note = "Tradução idiomática de alta qualidade com aceleração DX12/Vulkan.";
    } else if (ram >= 12 && cpu >= 6) {
      tier = "Balanceado (Qualidade / Velocidade)";
      whisper = "small (q5_1) — 181 MB";
      trans = gpu ? "TranslateGemma-4B (Q4_K_M wgpu) — 2.4 GB" : "NLLB-200 600M (INT8 CPU) — 616 MB";
      note = "Excelente precisão em séries/filmes com uso equilibrado de RAM.";
    } else if (ram >= 6) {
      tier = "Leve (CPU Quantizado)";
      whisper = "base (q5_1) — 57 MB";
      trans = "NLLB-200 600M (INT8 CPU) — 616 MB";
      note = "Perfil otimizado para notebooks sem travar a reprodução.";
    } else {
      tier = "Econômico (Mínimo RAM)";
      whisper = "tiny (q5_1) — 31 MB";
      trans = "NLLB-200 600M (INT8 CPU) — 616 MB";
      note = "Prioriza fluidez total em hardware modesto.";
    }
    document.getElementById("simTier").textContent = tier;
    document.getElementById("simWhisper").textContent = whisper;
    document.getElementById("simTrans").textContent = trans;
    document.getElementById("simNote").textContent = note;
  };
  [ramRange, cpuRange, gpuCheck].forEach((el) => el?.addEventListener("input", updateSim));
})();
