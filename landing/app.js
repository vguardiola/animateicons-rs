// animateicons-rs landing page — zero-dependency WAAPI icon engine + UI controls

const SVG_NS = "http://www.w3.org/2000/svg";

const EASE_MAP = {
  linear: "linear",
  easeIn: "cubic-bezier(0.42, 0, 1, 1)",
  easeOut: "cubic-bezier(0, 0, 0.58, 1)",
  easeInOut: "cubic-bezier(0.42, 0, 0.58, 1)",
};

// 18 authentic Lucide icons matching crates/animateicons-core
const ICONS = [
  {
    id: "bell-ring",
    variant: "Icon::LuBellRing",
    tags: "notification alert alarm",
    rootAnim: { origin: "50% 0%", rotate: [0, -12, 10.2, -6, 3, 0], dur: 1.1, ease: "easeInOut" },
    nodes: [
      { tag: "path", d: "M10.268 21a2 2 0 0 0 3.464 0", anim: { x: [0, 1.7, -1.4, 0.8, -0.4, 0], dur: 1.1, ease: "easeInOut" } },
      { tag: "path", d: "M22 8c0-2.3-.8-4.3-2-6", anim: { origin: "0% 100%", opacity: [1, 0.5, 1, 0.25, 1, 1], scale: [1, 0.6, 1.15, 0.7, 1.15, 1], times: [0, 0.18, 0.385, 0.59, 0.795, 1], dur: 1.1, delay: 0.07, ease: "easeOut" } },
      { tag: "path", d: "M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326" },
      { tag: "path", d: "M4 2C2.8 3.7 2 5.7 2 8", anim: { origin: "100% 100%", opacity: [1, 0.5, 1, 0.25, 1, 1], scale: [1, 0.6, 1.15, 0.7, 1.15, 1], times: [0, 0.18, 0.385, 0.59, 0.795, 1], dur: 1.1, delay: 0.07, ease: "easeOut" } },
    ],
  },
  {
    id: "settings",
    variant: "Icon::LuSettings",
    tags: "gear cog preferences config",
    nodes: [
      { tag: "path", d: "M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915", anim: { origin: "12px 12px", rotate: [0, 30, -6, 0], scale: [1, 1.05, 1.02, 1], times: [0, 0.4, 0.75, 1], dur: 0.9, ease: "easeInOut" } },
      { tag: "circle", cx: 12, cy: 12, r: 3, anim: { origin: "12px 12px", scale: [1, 1.25, 0.9, 1], times: [0, 0.35, 0.7, 1], dur: 0.6, ease: "easeInOut" } },
    ],
  },
  {
    id: "search",
    variant: "Icon::LuSearch",
    tags: "find magnifier query",
    nodes: [
      {
        tag: "g",
        anim: { origin: "12px 12px", x: [0, 2, -2, 1, 0], y: [0, -1, 2, -1, 0], rotate: [0, 6, -6, 4, 0], dur: 1.0, ease: "easeInOut" },
        children: [
          { tag: "circle", cx: 11, cy: 11, r: 8 },
          { tag: "path", d: "m21 21-4.34-4.34" },
        ],
      },
    ],
  },
  {
    id: "trash-2",
    variant: "Icon::LuTrash2",
    tags: "delete remove bin",
    nodes: [
      { tag: "path", d: "M10 11v6", anim: { y: [0, 5, 5, 0], opacity: [1, 0, 0, 1], times: [0, 0.35, 0.6, 1], dur: 0.9, ease: "easeInOut" } },
      { tag: "path", d: "M14 11v6", anim: { y: [0, 5, 5, 0], opacity: [1, 0, 0, 1], times: [0, 0.35, 0.6, 1], dur: 0.9, ease: "easeInOut" } },
      { tag: "path", d: "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6", anim: { origin: "12px 22px", y: [0, 0, 1, 0], scaleY: [1, 1, 0.94, 1], times: [0, 0.55, 0.75, 1], dur: 0.9, ease: "easeOut" } },
      {
        tag: "g",
        anim: { origin: "3px 6px", rotate: [0, -24, -24, 0], times: [0, 0.2, 0.55, 1], dur: 0.9, ease: "easeInOut" },
        children: [
          { tag: "path", d: "M3 6h18" },
          { tag: "path", d: "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" },
        ],
      },
    ],
  },
  {
    id: "download",
    variant: "Icon::LuDownload",
    tags: "save export file",
    nodes: [
      {
        tag: "g",
        anim: { y: [0, 4, -4, 0], opacity: [1, 0, 0, 1], times: [0, 0.4, 0.5, 1], dur: 0.8, ease: "easeInOut" },
        children: [
          { tag: "path", d: "M12 15V3" },
          { tag: "path", d: "m7 10 5 5 5-5" },
        ],
      },
      { tag: "path", d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4", anim: { y: [0, 0, 1, 0], times: [0, 0.75, 0.9, 1], dur: 0.8, ease: "easeInOut" } },
    ],
  },
  {
    id: "house",
    variant: "Icon::LuHouse",
    tags: "home dashboard main",
    nodes: [
      {
        tag: "g",
        anim: { origin: "12px 21px", scale: [1, 0.8, 1.06, 1], times: [0, 0.35, 0.75, 1], dur: 0.7, ease: "easeInOut" },
        children: [
          { tag: "path", d: "M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" },
          { tag: "path", d: "M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8", dasharray: 25, anim: { dashoffset: [25, 0], opacity: [0, 1], dur: 0.45, delay: 0.35, ease: "easeOut" } },
        ],
      },
    ],
  },
  {
    id: "folder-open",
    variant: "Icon::LuFolderOpen",
    tags: "directory files explorer",
    nodes: [
      { tag: "path", d: "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2", anim: { origin: "12px 20px", y: [0, -1.2, 0.4, 0], times: [0, 0.35, 0.7, 1], dur: 0.6, ease: "easeInOut" } },
    ],
  },
  {
    id: "refresh-cw",
    variant: "Icon::LuRefreshCw",
    tags: "reload sync spin",
    nodes: [
      { tag: "path", d: "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8M21 3v5h-5M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16M8 16H3v5", anim: { origin: "12px 12px", rotate: [0, 180], scale: [1, 0.92, 1], dur: 0.9, ease: "easeInOut" } },
    ],
  },
  {
    id: "check",
    variant: "Icon::LuCheck",
    tags: "done confirm ok tick",
    nodes: [
      { tag: "path", d: "M5 13l4 4L19 7", dasharray: 20, anim: { origin: "12px 12px", dashoffset: [20, 0], scale: [0.9, 1.12, 1], opacity: [0, 1, 1], times: [0, 0.6, 1], dur: 0.55, ease: "easeOut" } },
    ],
  },
  {
    id: "copy",
    variant: "Icon::LuCopy",
    tags: "clipboard duplicate",
    nodes: [
      { tag: "rect", x: 8, y: 8, width: 14, height: 14, rx: 2, ry: 2, anim: { origin: "15px 15px", x: [0, -3, 0], y: [0, -3, 0], rotate: [0, 180, 360], dur: 0.9, ease: "easeInOut" } },
      { tag: "path", d: "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2", anim: { x: [0, 3, 0], y: [0, 3, 0], dur: 0.9, ease: "easeInOut" } },
    ],
  },
  {
    id: "sun",
    variant: "Icon::LuSun",
    tags: "theme light weather",
    rootAnim: { origin: "12px 12px", rotate: [0, 14, -6, 0], times: [0, 0.4, 0.75, 1], dur: 0.8, ease: "easeInOut" },
    nodes: [
      { tag: "circle", cx: 12, cy: 12, r: 4, anim: { origin: "12px 12px", scale: [1, 1.18, 1], dur: 0.8, ease: "easeInOut" } },
      { tag: "path", d: "M12 2v2M12 20v2m-7.07-17.07 1.41 1.41m11.32 11.32 1.41 1.41M2 12h2M20 12h2m-15.66 5.66-1.41 1.41M19.07 4.93l-1.41 1.41", anim: { opacity: [1, 0.65, 1], dur: 0.8, ease: "easeInOut" } },
    ],
  },
  {
    id: "heart",
    variant: "Icon::LuHeart",
    tags: "like favorite love",
    nodes: [
      { tag: "path", d: "M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5", anim: { origin: "12px 12px", scale: [1, 1.13, 0.97, 1.07, 1], times: [0, 0.25, 0.5, 0.75, 1], dur: 0.8, ease: "easeInOut" } },
    ],
  },
  {
    id: "sparkles",
    variant: "Icon::LuSparkles",
    tags: "magic ai star shine",
    nodes: [
      { tag: "path", d: "M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z", anim: { origin: "12px 12px", rotate: [0, 14, -8, 0], scale: [1, 1.1, 0.95, 1], times: [0, 0.35, 0.7, 1], dur: 0.8, ease: "easeInOut" } },
      { tag: "g", anim: { origin: "20px 4px", rotate: [0, 45, 0], scale: [1, 1.3, 1], dur: 0.6, delay: 0.12, ease: "easeInOut" }, children: [{ tag: "path", d: "M20 2v4" }, { tag: "path", d: "M22 4h-4" }] },
      { tag: "circle", cx: 4, cy: 20, r: 2, anim: { origin: "4px 20px", scale: [1, 1.4, 0.9, 1], times: [0, 0.35, 0.7, 1], dur: 0.5, delay: 0.25, ease: "easeInOut" } },
    ],
  },
  {
    id: "lock",
    variant: "Icon::LuLock",
    tags: "security auth password",
    rootAnim: { origin: "12px 12px", x: [0, -3, 3, -3, 0], rotate: [0, -2, 2, -2, 0], dur: 0.55, ease: "easeInOut" },
    nodes: [
      { tag: "rect", x: 3, y: 11, width: 18, height: 11, rx: 2, ry: 2 },
      { tag: "path", d: "M7 11V7a5 5 0 0 1 10 0v4" },
    ],
  },
  {
    id: "send",
    variant: "Icon::LuSend",
    tags: "message mail plane",
    nodes: [
      {
        tag: "g",
        anim: { x: [0, 10, -10, 0], y: [0, -10, 10, 0], opacity: [1, 0, 0, 1], times: [0, 0.4, 0.45, 1], dur: 0.9, ease: "easeInOut" },
        children: [
          { tag: "path", d: "M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z" },
          { tag: "path", d: "m21.854 2.147-10.94 10.939" },
        ],
      },
    ],
  },
  {
    id: "terminal",
    variant: "Icon::LuTerminal",
    tags: "cli shell code console",
    nodes: [
      { tag: "path", d: "M12 19h8", anim: { opacity: [1, 0.1, 1, 0.1, 1], dur: 0.7, delay: 0.15, ease: "easeInOut" } },
      { tag: "path", d: "m4 17 6-6-6-6", anim: { x: [0, 2, -0.4, 0], times: [0, 0.4, 0.75, 1], dur: 0.5, ease: "easeInOut" } },
    ],
  },
  {
    id: "wifi",
    variant: "Icon::LuWifi",
    tags: "network signal internet",
    nodes: [
      { tag: "path", d: "M12 20h.01", anim: { origin: "12px 20px", scale: [1, 1.7, 1], dur: 0.4, ease: "easeInOut" } },
      { tag: "path", d: "M2 8.82a15 15 0 0 1 20 0", anim: { y: [0, -1.5, 0.4, 0], times: [0, 0.35, 0.7, 1], dur: 0.6, delay: 0.26, ease: "easeInOut" } },
      { tag: "path", d: "M5 12.859a10 10 0 0 1 14 0", anim: { y: [0, -1.5, 0.4, 0], times: [0, 0.35, 0.7, 1], dur: 0.6, delay: 0.18, ease: "easeInOut" } },
      { tag: "path", d: "M8.5 16.429a5 5 0 0 1 7 0", anim: { y: [0, -1.5, 0.4, 0], times: [0, 0.35, 0.7, 1], dur: 0.6, delay: 0.1, ease: "easeInOut" } },
    ],
  },
  {
    id: "flame",
    variant: "Icon::LuFlame",
    tags: "fire hot performance rust",
    nodes: [
      { tag: "path", d: "M12 3q1 4 4 6.5t3 5.5a1 1 0 0 1-14 0 5 5 0 0 1 1-3 1 1 0 0 0 5 0c0-2-1.5-3-1.5-5q0-2 2.5-4", anim: { origin: "12px 21px", scaleX: [1, 0.93, 1.04, 0.98, 1], scaleY: [1, 1.08, 0.95, 1.03, 1], skewX: [0, -5, 4, -2, 0], dur: 0.8, ease: "easeInOut" } },
    ],
  },
];

const ICON_MAP = new Map(ICONS.map((ic) => [ic.id, ic]));

const state = {
  lang: "en",
  size: 36,
  durationScale: 1.0,
  strokeWidth: 2.0,
  looping: false,
  loopTimer: null,
  visibleCount: ICONS.length,
};

const SUPPORTED_LANGS = new Set(["en", "es", "ca"]);

const TRANSLATIONS = {
  en: {
    meta_title: "animateicons-rs — 1,500 Native Animated Icons for Rust",
    meta_desc:
      "Native Rust port of AnimateIcons (by Avijit Dey): 1,500 animated vector icons (999 Lucide + 501 Huge) for egui, Iced, Slint, GTK4, and tiny-skia. No WebView, 0% idle CPU.",
    skip_link: "Skip to content",
    brand_aria: "animateicons-rs home",
    nav_aria: "Main navigation",
    nav_origin: "AnimateIcons",
    nav_playground: "Playground",
    nav_frameworks: "Frameworks",
    nav_architecture: "Architecture",
    nav_licenses: "Licenses",
    lang_switcher_aria: "Language",
    theme_to_light: "Switch to light theme",
    theme_to_dark: "Switch to dark theme",
    header_cta: "Get started",
    hero_eyebrow: "Native Rust port of AnimateIcons · 1,500 icons · No WebView",
    hero_title: 'Native animated icons for your <span class="text-gradient">Rust</span> apps.',
    hero_lead:
      'A declarative keyframe engine over <code>kurbo::BezPath</code> compiled once and ready for <strong>egui</strong>, <strong>Iced</strong>, <strong>Slint</strong>, <strong>GTK4</strong>, and <strong>tiny-skia</strong>. Faithfully ported from <a class="inline-link" href="https://animateicons.in" target="_blank" rel="noreferrer">AnimateIcons</a> with <strong>0% idle CPU</strong>.',
    hero_cta_primary: "Explore Playground",
    hero_cta_secondary: "View framework code",
    btn_copy: "Copy",
    copy_cargo_aria: "Copy cargo add command",
    hero_demo_aria: "Interactive preview of a native Rust desktop toolbar",
    toolbar_aria: "Interactive toolbar",
    tb_home: "Home (Icon::LuHouse)",
    tb_folder: "Open folder",
    tb_search: "Search",
    tb_refresh: "Reload",
    tb_download: "Download",
    tb_copy: "Copy",
    tb_delete: "Delete",
    tb_bell: "Notifications",
    tb_settings: "Settings",
    window_hint: "Hover or click any icon in the window to see the real animation.",
    stats_aria: "Key metrics",
    stat_icons_num: "1,500",
    stat_icons_label: "Icons (999 Lucide + 501 Huge)",
    stat_backends_label: "Native Rust GUI backends",
    stat_cpu_label: "Idle CPU (on-demand repainting)",
    stat_license_label: "100% permissive core & icons",
    origin_kicker: "Original project & attribution",
    origin_title: 'Built on the original <span class="text-gradient">AnimateIcons</span>',
    origin_desc:
      '<code>animateicons-rs</code> is an independent native Rust port of <a class="inline-link" href="https://animateicons.in" target="_blank" rel="noreferrer"><strong>AnimateIcons</strong></a>, the open-source animated icon library created by <strong>Avijit Dey</strong> (<code>Avijit07x</code>) under the MIT License. All 1,500 SVG definitions, Motion keyframe tracks, and cubic-Bézier timings originate directly from the upstream AnimateIcons project.',
    origin_btn_web: "Visit animateicons.in ↗",
    origin_btn_github: "Avijit07x/animateicons on GitHub ↗",
    origin_upstream_badge: "Upstream · Web",
    origin_upstream_desc: "Original project by Avijit Dey for React, Motion, and web interfaces.",
    origin_port_badge: "This port · Native Rust",
    origin_port_desc: "Same 1,500 icons and keyframes compiled to kurbo::BezPath for Rust desktop apps.",
    pg_kicker: "Live Playground",
    pg_title: "Try them right now",
    pg_desc:
      "Interactive sample from the catalog using the exact same keyframes and <code>cubic-bezier</code> curves. Click any icon to copy its Rust variant (<code>Icon::Lu...</code>).",
    pg_search_sr: "Search icons",
    pg_search_placeholder: "Search icon (bell, settings, trash, wifi...)",
    pg_size: "Size",
    pg_duration: "Duration",
    pg_stroke: "Stroke",
    pg_play_all: "Play all",
    pg_pause_all: "Pause all",
    pg_card_title_prefix: "Copy",
    pg_foot:
      'Showing <strong id="visible-count">18</strong> featured icons on the web · The <code>animateicons-core</code> crate includes all <strong>1,500</strong> icons via feature flags (<code>lucide</code> and <code>huge</code>).',
    fw_kicker: "Native integration",
    fw_title: "One engine, five frameworks",
    fw_desc:
      "Pick the adapter for your desktop stack. Every backend shares <code>animateicons-core</code> and the same 1,500 definitions.",
    fw_tablist_aria: "Native Rust frameworks",
    fw_egui_desc:
      "Native <code>egui::Widget</code> over <code>egui::Painter</code> with lazy global caching (<code>OnceLock</code>) and 0% idle CPU.",
    fw_egui_b1: "Triggers: <code>Hover</code>, <code>Loop</code>, <code>Active(bool)</code>, and <code>Static</code>",
    fw_egui_b2: "Rounded caps (<code>LineCap::Round</code>) and filled shape support",
    fw_egui_b3: "Demo with searchable gallery of all 1,500 icons",
    fw_iced_desc:
      "<code>iced::widget::canvas::Program</code> translating <code>kurbo::BezPath</code> directly into native Iced 0.13 vector curves.",
    fw_iced_b1: "GPU / <code>tiny-skia</code> strokes with <code>LineCap::Round</code>",
    fw_iced_b2: "Vsync-driven frames via <code>iced::window::frames()</code>",
    fw_iced_b3: "Direct <code>.on_click(Message)</code> and hover color support",
    fw_slint_desc:
      "Rasterizes each frame at HiDPI density into a <code>slint::Image</code> via <code>animateicons-tiny-skia</code> for your <code>.slint</code> components.",
    fw_slint_b1: "Subpixel CPU antialiasing with zero GPU requirements",
    fw_slint_b2: "Works with software, FemtoVG, and Skia renderers",
    fw_slint_b3: "License note: review Slint's GPLv3 / Royalty-Free / Commercial options",
    fw_gtk4_desc:
      "<code>gtk4::DrawingArea</code> widget drawing vector paths directly onto <code>cairo::Context</code> with <code>EventControllerMotion</code> and <code>add_tick_callback</code>.",
    fw_gtk4_b1: "Native integration with GTK4 FrameClock / Wayland / X11",
    fw_gtk4_b2: "Direct quadratic and cubic curves in Cairo",
    fw_gtk4_b3: "No WebKitGTK or intermediate textures required",
    fw_skia_desc:
      "CPU vector rasterizer to RGBA <code>tiny_skia::Pixmap</code>. Ideal for <strong>Bevy</strong> textures, <code>softbuffer</code>, sprite export, or headless servers.",
    fw_skia_b1: "Direct premultiplied RGBA buffer or PNG output",
    fw_skia_b2: "Reuse buffers with <code>render_into_pixmap</code> without reallocating",
    fw_skia_b3: "BSD-3-Clause + MIT licensed",
    arch_kicker: "Technical design",
    arch_title: "Built for native performance",
    arch_pipeline_aria: "Architecture pipeline",
    pipe_1_title: "AnimateIcons Catalog ↗",
    pipe_1_desc: "1,500 SVGs + Motion keyframes",
    pipe_2_desc: "Static Rust code + feature flags",
    pipe_3_desc: "kurbo::BezPath + cubic-bezier engine",
    pipe_4_title: "Your native app",
    feat_1_title: "Compile once, zero per-frame parsing",
    feat_1_desc:
      "Each icon is parsed once into <code>kurbo::BezPath</code> with a precomputed bounding box. During animation only 2D affine matrices and <code>kurbo::dash</code> are evaluated.",
    feat_2_title: "True Motion / CSS fidelity",
    feat_2_desc:
      "Supports <code>x</code>, <code>y</code>, <code>rotate</code>, <code>scale</code>, <code>scaleX/Y</code>, <code>skewX/Y</code>, <code>opacity</code>, <code>stroke-dashoffset</code>, <code>pathLength</code>, <code>times</code>, <code>delay</code>, and viewBox or bbox origins.",
    feat_3_title: "Granular feature flags",
    feat_3_desc:
      "Enable only <code>lucide</code> (999) or <code>huge</code> (501) in <code>Cargo.toml</code> to keep compile times minimal (~3s for the full catalog) and binaries lean.",
    lic_kicker: "Legal transparency",
    lic_title: "Clear licenses from day one",
    lic_desc:
      'All upstream notices are preserved in <a class="inline-link" href="https://github.com/vguardiola/animateicons-rs/blob/main/LICENSE" target="_blank" rel="noreferrer"><code>LICENSE</code></a> and <a class="inline-link" href="https://github.com/vguardiola/animateicons-rs/blob/main/THIRD_PARTY_NOTICES.md" target="_blank" rel="noreferrer"><code>THIRD_PARTY_NOTICES.md</code></a>.',
    lic_1_desc:
      'Workspace Rust code and animation definitions ported from <a class="inline-link" href="https://github.com/Avijit07x/animateicons" target="_blank" rel="noreferrer"><code>Avijit07x/animateicons</code></a> (by Avijit Dey).',
    lic_2_desc:
      "All 999 Lucide icons (ISC + Feather MIT) and 501 Hugeicons Free icons (MIT) allow commercial use with attribution.",
    lic_3_badge: "GUI Note",
    lic_3_title: "Optional backends",
    lic_3_desc:
      "<code>egui</code>, <code>iced</code>, and <code>tiny-skia</code> are MIT/Apache-2.0/BSD-3. <code>gtk4</code> links LGPL-2.1 and <code>slint</code> offers GPLv3, Royalty-Free, or Commercial.",
    footer_credit:
      '<a class="inline-link" href="https://github.com/vguardiola/animateicons-rs" target="_blank" rel="noreferrer"><strong>animateicons-rs</strong></a> — Native Rust port of <a class="inline-link" href="https://animateicons.in" target="_blank" rel="noreferrer">AnimateIcons</a> by Avijit Dey (<a class="inline-link" href="https://github.com/Avijit07x/animateicons" target="_blank" rel="noreferrer">GitHub</a>).',
    footer_upstream: "Upstream GitHub",
    toast_copied: "Copied",
  },
  es: {
    meta_title: "animateicons-rs — 1.500 iconos animados nativos para Rust",
    meta_desc:
      "Port nativo en Rust de AnimateIcons (de Avijit Dey): 1.500 iconos vectoriales animados (999 Lucide + 501 Huge) para egui, Iced, Slint, GTK4 y tiny-skia. Sin WebView, 0% CPU en reposo.",
    skip_link: "Saltar al contenido",
    brand_aria: "animateicons-rs inicio",
    nav_aria: "Navegación principal",
    nav_origin: "AnimateIcons",
    nav_playground: "Playground",
    nav_frameworks: "Frameworks",
    nav_architecture: "Arquitectura",
    nav_licenses: "Licencias",
    lang_switcher_aria: "Idioma",
    theme_to_light: "Cambiar a tema claro",
    theme_to_dark: "Cambiar a tema oscuro",
    header_cta: "Empezar",
    hero_eyebrow: "Port nativo en Rust de AnimateIcons · 1.500 iconos · Sin WebView",
    hero_title: 'Iconos animados nativos para tus apps en <span class="text-gradient">Rust</span>.',
    hero_lead:
      'Motor declarativo de keyframes sobre <code>kurbo::BezPath</code> compilado una sola vez y listo para <strong>egui</strong>, <strong>Iced</strong>, <strong>Slint</strong>, <strong>GTK4</strong> y <strong>tiny-skia</strong>. Portado fielmente de <a class="inline-link" href="https://animateicons.in" target="_blank" rel="noreferrer">AnimateIcons</a> con <strong>0% de CPU en reposo</strong>.',
    hero_cta_primary: "Explorar Playground",
    hero_cta_secondary: "Ver código por framework",
    btn_copy: "Copiar",
    copy_cargo_aria: "Copiar comando cargo add",
    hero_demo_aria: "Vista previa interactiva de una barra de herramientas nativa en Rust",
    toolbar_aria: "Barra de herramientas interactiva",
    tb_home: "Inicio (Icon::LuHouse)",
    tb_folder: "Abrir carpeta",
    tb_search: "Buscar",
    tb_refresh: "Recargar",
    tb_download: "Descargar",
    tb_copy: "Copiar",
    tb_delete: "Eliminar",
    tb_bell: "Notificaciones",
    tb_settings: "Ajustes",
    window_hint: "Pasa el ratón o haz clic en cualquier icono de la ventana para ver la animación real.",
    stats_aria: "Cifras clave",
    stat_icons_num: "1.500",
    stat_icons_label: "Iconos (999 Lucide + 501 Huge)",
    stat_backends_label: "Backends nativos de Rust",
    stat_cpu_label: "CPU en reposo (repintado bajo demanda)",
    stat_license_label: "Core e iconos 100% permisivos",
    origin_kicker: "Proyecto original y atribución",
    origin_title: 'Basado en el <span class="text-gradient">AnimateIcons</span> original',
    origin_desc:
      '<code>animateicons-rs</code> es un port independiente y nativo en Rust de <a class="inline-link" href="https://animateicons.in" target="_blank" rel="noreferrer"><strong>AnimateIcons</strong></a>, la librería open-source de iconos animados creada por <strong>Avijit Dey</strong> (<code>Avijit07x</code>) bajo licencia MIT. Todas las 1.500 definiciones SVG, pistas de keyframes de Motion y curvas cubic-Bézier proceden directamente del proyecto original AnimateIcons.',
    origin_btn_web: "Visitar animateicons.in ↗",
    origin_btn_github: "Avijit07x/animateicons en GitHub ↗",
    origin_upstream_badge: "Proyecto original · Web",
    origin_upstream_desc: "Proyecto original de Avijit Dey para React, Motion e interfaces web.",
    origin_port_badge: "Este port · Rust nativo",
    origin_port_desc: "Los mismos 1.500 iconos y keyframes compilados a kurbo::BezPath para apps de escritorio en Rust.",
    pg_kicker: "Playground en vivo",
    pg_title: "Pruébalos ahora mismo",
    pg_desc:
      "Muestra interactiva de iconos del catálogo con sus mismos keyframes y curvas <code>cubic-bezier</code>. Haz clic en cualquiera para copiar su variante Rust (<code>Icon::Lu...</code>).",
    pg_search_sr: "Buscar iconos",
    pg_search_placeholder: "Buscar icono (bell, settings, trash, wifi...)",
    pg_size: "Tamaño",
    pg_duration: "Duración",
    pg_stroke: "Trazo",
    pg_play_all: "Reproducir todos",
    pg_pause_all: "Pausar todos",
    pg_card_title_prefix: "Copiar",
    pg_foot:
      'Mostrando <strong id="visible-count">18</strong> iconos destacados en la web · El crate <code>animateicons-core</code> incluye los <strong>1.500</strong> completos activables por <em>feature flags</em> (<code>lucide</code> y <code>huge</code>).',
    fw_kicker: "Integración nativa",
    fw_title: "Un solo motor, cinco frameworks",
    fw_desc:
      "Elige el adaptador para tu stack de escritorio. Todos comparten <code>animateicons-core</code> y las mismas 1.500 definiciones.",
    fw_tablist_aria: "Frameworks nativos de Rust",
    fw_egui_desc:
      "Widget nativo <code>egui::Widget</code> sobre <code>egui::Painter</code> con caché global perezosa (<code>OnceLock</code>) y 0% CPU en reposo.",
    fw_egui_b1: "Triggers: <code>Hover</code>, <code>Loop</code>, <code>Active(bool)</code> y <code>Static</code>",
    fw_egui_b2: "Remates redondeados (<code>LineCap::Round</code>) y soporte de rellenos",
    fw_egui_b3: "Demo con galería buscable de los 1.500 iconos",
    fw_iced_desc:
      "<code>iced::widget::canvas::Program</code> que traduce directamente <code>kurbo::BezPath</code> a curvas vectoriales nativas de Iced 0.13.",
    fw_iced_b1: "Trazos acelerados por GPU / <code>tiny-skia</code> con <code>LineCap::Round</code>",
    fw_iced_b2: "Sincronizado con vsync vía <code>iced::window::frames()</code>",
    fw_iced_b3: "Soporte directo de <code>.on_click(Message)</code> y color en hover",
    fw_slint_desc:
      "Rasteriza cada frame a alta densidad (HiDPI) en un <code>slint::Image</code> mediante <code>animateicons-tiny-skia</code> para integrarlo en tus componentes <code>.slint</code>.",
    fw_slint_b1: "Antialiasing subpíxel en CPU sin requisitos de GPU",
    fw_slint_b2: "Compatible con el renderer software, FemtoVG y Skia",
    fw_slint_b3: "Nota de licencia: revisa las opciones GPLv3 / Royalty-Free / Comercial de Slint",
    fw_gtk4_desc:
      "Widget <code>gtk4::DrawingArea</code> que dibuja los paths vectoriales directamente sobre <code>cairo::Context</code> con <code>EventControllerMotion</code> y <code>add_tick_callback</code>.",
    fw_gtk4_b1: "Integración nativa con el FrameClock de GTK4 / Wayland / X11",
    fw_gtk4_b2: "Curvas cuadráticas y cúbicas directas en Cairo",
    fw_gtk4_b3: "Sin dependencias de WebKitGTK ni texturas intermedias",
    fw_skia_desc:
      "Rasterizador vectorial en CPU a <code>tiny_skia::Pixmap</code> RGBA. Ideal para texturas de <strong>Bevy</strong>, <code>softbuffer</code>, exportación de sprites o servidores headless.",
    fw_skia_b1: "Salida directa a buffer RGBA premultiplicado o PNG",
    fw_skia_b2: "Reutiliza buffers con <code>render_into_pixmap</code> sin realocar",
    fw_skia_b3: "Licencia BSD-3-Clause + MIT",
    arch_kicker: "Diseño técnico",
    arch_title: "Construido para rendimiento nativo",
    arch_pipeline_aria: "Pipeline de arquitectura",
    pipe_1_title: "Catálogo AnimateIcons ↗",
    pipe_1_desc: "1.500 SVGs + keyframes Motion",
    pipe_2_desc: "Código estático Rust + feature flags",
    pipe_3_desc: "kurbo::BezPath + motor cubic-bezier",
    pipe_4_title: "Tu app nativa",
    feat_1_title: "Compilación única, cero parseo por frame",
    feat_1_desc:
      "Cada icono se parsea una sola vez a <code>kurbo::BezPath</code> con su <em>bounding box</em> precalculado. Durante la animación solo se evalúan matrices afines 2D y <code>kurbo::dash</code>.",
    feat_2_title: "Fidelidad real a Motion / CSS",
    feat_2_desc:
      "Soporta <code>x</code>, <code>y</code>, <code>rotate</code>, <code>scale</code>, <code>scaleX/Y</code>, <code>skewX/Y</code>, <code>opacity</code>, <code>stroke-dashoffset</code>, <code>pathLength</code>, <code>times</code>, <code>delay</code> y orígenes relativos al <em>viewBox</em> o <em>bbox</em>.",
    feat_3_title: "Feature flags granulares",
    feat_3_desc:
      "Activa solo <code>lucide</code> (999) o <code>huge</code> (501) desde <code>Cargo.toml</code> para mantener tiempos de compilación mínimos (~3s para todo el catálogo) y binarios ligeros.",
    lic_kicker: "Transparencia legal",
    lic_title: "Licencias claras desde el primer día",
    lic_desc:
      'Todos los avisos upstream se incluyen en <a class="inline-link" href="https://github.com/vguardiola/animateicons-rs/blob/main/LICENSE" target="_blank" rel="noreferrer"><code>LICENSE</code></a> y <a class="inline-link" href="https://github.com/vguardiola/animateicons-rs/blob/main/THIRD_PARTY_NOTICES.md" target="_blank" rel="noreferrer"><code>THIRD_PARTY_NOTICES.md</code></a>.',
    lic_1_desc:
      'Código Rust del workspace y definiciones de animaciones portadas de <a class="inline-link" href="https://github.com/Avijit07x/animateicons" target="_blank" rel="noreferrer"><code>Avijit07x/animateicons</code></a> (de Avijit Dey).',
    lic_2_desc:
      "Los 999 iconos de Lucide (ISC + Feather MIT) y los 501 de Hugeicons Free (MIT) permiten uso comercial conservando atribución.",
    lic_3_badge: "Nota GUI",
    lic_3_title: "Backends opcionales",
    lic_3_desc:
      "<code>egui</code>, <code>iced</code> y <code>tiny-skia</code> son MIT/Apache-2.0/BSD-3. <code>gtk4</code> enlaza LGPL-2.1 y <code>slint</code> ofrece GPLv3, Royalty-Free o Comercial.",
    footer_credit:
      '<a class="inline-link" href="https://github.com/vguardiola/animateicons-rs" target="_blank" rel="noreferrer"><strong>animateicons-rs</strong></a> — Port nativo en Rust basado en <a class="inline-link" href="https://animateicons.in" target="_blank" rel="noreferrer">AnimateIcons</a> de Avijit Dey (<a class="inline-link" href="https://github.com/Avijit07x/animateicons" target="_blank" rel="noreferrer">GitHub</a>).',
    footer_upstream: "GitHub original",
    toast_copied: "Copiado",
  },
  ca: {
    meta_title: "animateicons-rs — 1.500 icones animades natives per a Rust",
    meta_desc:
      "Port natiu en Rust d'AnimateIcons (d'Avijit Dey): 1.500 icones vectorials animades (999 Lucide + 501 Huge) per a egui, Iced, Slint, GTK4 i tiny-skia. Sense WebView, 0% CPU en repòs.",
    skip_link: "Saltar al contingut",
    brand_aria: "animateicons-rs inici",
    nav_aria: "Navegació principal",
    nav_origin: "AnimateIcons",
    nav_playground: "Playground",
    nav_frameworks: "Frameworks",
    nav_architecture: "Arquitectura",
    nav_licenses: "Llicències",
    lang_switcher_aria: "Idioma",
    theme_to_light: "Canviar al tema clar",
    theme_to_dark: "Canviar al tema fosc",
    header_cta: "Començar",
    hero_eyebrow: "Port natiu en Rust d'AnimateIcons · 1.500 icones · Sense WebView",
    hero_title: 'Icones animades natives per a les teves apps en <span class="text-gradient">Rust</span>.',
    hero_lead:
      'Motor declaratiu de keyframes sobre <code>kurbo::BezPath</code> compilat una sola vegada i llest per a <strong>egui</strong>, <strong>Iced</strong>, <strong>Slint</strong>, <strong>GTK4</strong> i <strong>tiny-skia</strong>. Portat fidelment d\'<a class="inline-link" href="https://animateicons.in" target="_blank" rel="noreferrer">AnimateIcons</a> amb <strong>0% de CPU en repòs</strong>.',
    hero_cta_primary: "Explorar el Playground",
    hero_cta_secondary: "Veure codi per framework",
    btn_copy: "Copiar",
    copy_cargo_aria: "Copiar l'ordre cargo add",
    hero_demo_aria: "Vista prèvia interactiva d'una barra d'eines nativa en Rust",
    toolbar_aria: "Barra d'eines interactiva",
    tb_home: "Inici (Icon::LuHouse)",
    tb_folder: "Obrir carpeta",
    tb_search: "Cercar",
    tb_refresh: "Recarregar",
    tb_download: "Descarregar",
    tb_copy: "Copiar",
    tb_delete: "Eliminar",
    tb_bell: "Notificacions",
    tb_settings: "Configuració",
    window_hint: "Passa el ratolí o fes clic en qualsevol icona de la finestra per veure l'animació real.",
    stats_aria: "Xifres clau",
    stat_icons_num: "1.500",
    stat_icons_label: "Icones (999 Lucide + 501 Huge)",
    stat_backends_label: "Backends natius de Rust",
    stat_cpu_label: "CPU en repòs (repintat sota demanda)",
    stat_license_label: "Core i icones 100% permissius",
    origin_kicker: "Projecte original i atribució",
    origin_title: 'Basat en l\'<span class="text-gradient">AnimateIcons</span> original',
    origin_desc:
      '<code>animateicons-rs</code> és un port independent i natiu en Rust d\'<a class="inline-link" href="https://animateicons.in" target="_blank" rel="noreferrer"><strong>AnimateIcons</strong></a>, la llibreria de codi obert d\'icones animades creada per <strong>Avijit Dey</strong> (<code>Avijit07x</code>) sota llicència MIT. Totes les 1.500 definicions SVG, pistes de keyframes de Motion i corbes cubic-Bézier provenen directament del projecte original AnimateIcons.',
    origin_btn_web: "Visitar animateicons.in ↗",
    origin_btn_github: "Avijit07x/animateicons a GitHub ↗",
    origin_upstream_badge: "Projecte original · Web",
    origin_upstream_desc: "Projecte original d'Avijit Dey per a React, Motion i interfícies web.",
    origin_port_badge: "Aquest port · Rust natiu",
    origin_port_desc: "Les mateixes 1.500 icones i keyframes compilats a kurbo::BezPath per a apps d'escriptori en Rust.",
    pg_kicker: "Playground en viu",
    pg_title: "Prova-les ara mateix",
    pg_desc:
      "Mostra interactiva d'icones del catàleg amb els mateixos keyframes i corbes <code>cubic-bezier</code>. Fes clic en qualsevol per copiar-ne la variant Rust (<code>Icon::Lu...</code>).",
    pg_search_sr: "Cercar icones",
    pg_search_placeholder: "Cercar icona (bell, settings, trash, wifi...)",
    pg_size: "Mida",
    pg_duration: "Durada",
    pg_stroke: "Traç",
    pg_play_all: "Reproduir tots",
    pg_pause_all: "Pausar tots",
    pg_card_title_prefix: "Copiar",
    pg_foot:
      'Mostrant <strong id="visible-count">18</strong> icones destacades al web · El crate <code>animateicons-core</code> inclou les <strong>1.500</strong> completes activables per <em>feature flags</em> (<code>lucide</code> i <code>huge</code>).',
    fw_kicker: "Integració nativa",
    fw_title: "Un sol motor, cinc frameworks",
    fw_desc:
      "Tria l'adaptador per al teu stack d'escriptori. Tots comparteixen <code>animateicons-core</code> i les mateixes 1.500 definicions.",
    fw_tablist_aria: "Frameworks natius de Rust",
    fw_egui_desc:
      "Widget natiu <code>egui::Widget</code> sobre <code>egui::Painter</code> amb memòria cau global mandrosa (<code>OnceLock</code>) i 0% CPU en repòs.",
    fw_egui_b1: "Activadors: <code>Hover</code>, <code>Loop</code>, <code>Active(bool)</code> i <code>Static</code>",
    fw_egui_b2: "Extrems arrodonits (<code>LineCap::Round</code>) i suport de farciments",
    fw_egui_b3: "Demo amb galeria cercable de les 1.500 icones",
    fw_iced_desc:
      "<code>iced::widget::canvas::Program</code> que tradueix directament <code>kurbo::BezPath</code> a corbes vectorials natives d'Iced 0.13.",
    fw_iced_b1: "Traços accelerats per GPU / <code>tiny-skia</code> amb <code>LineCap::Round</code>",
    fw_iced_b2: "Sincronitzat amb vsync via <code>iced::window::frames()</code>",
    fw_iced_b3: "Suport directe de <code>.on_click(Message)</code> i color en hover",
    fw_slint_desc:
      "Rasteritza cada fotograma en alta densitat (HiDPI) en un <code>slint::Image</code> mitjançant <code>animateicons-tiny-skia</code> per integrar-lo als teus components <code>.slint</code>.",
    fw_slint_b1: "Antialiàsing subpíxel en CPU sense requisits de GPU",
    fw_slint_b2: "Compatible amb els renderitzadors software, FemtoVG i Skia",
    fw_slint_b3: "Nota de llicència: revisa les opcions GPLv3 / Royalty-Free / Comercial de Slint",
    fw_gtk4_desc:
      "Widget <code>gtk4::DrawingArea</code> que dibuixa els camins vectorials directament sobre <code>cairo::Context</code> amb <code>EventControllerMotion</code> i <code>add_tick_callback</code>.",
    fw_gtk4_b1: "Integració nativa amb el FrameClock de GTK4 / Wayland / X11",
    fw_gtk4_b2: "Corbes quadràtiques i cúbiques directes en Cairo",
    fw_gtk4_b3: "Sense dependències de WebKitGTK ni textures intermèdies",
    fw_skia_desc:
      "Rasteritzador vectorial en CPU a <code>tiny_skia::Pixmap</code> RGBA. Ideal per a textures de <strong>Bevy</strong>, <code>softbuffer</code>, exportació d'sprites o servidors headless.",
    fw_skia_b1: "Sortida directa a búfer RGBA premultiplicat o PNG",
    fw_skia_b2: "Reutilitza búfers amb <code>render_into_pixmap</code> sense tornar a reservar memòria",
    fw_skia_b3: "Llicència BSD-3-Clause + MIT",
    arch_kicker: "Disseny tècnic",
    arch_title: "Construït per a rendiment natiu",
    arch_pipeline_aria: "Pipeline d'arquitectura",
    pipe_1_title: "Catàleg AnimateIcons ↗",
    pipe_1_desc: "1.500 SVGs + keyframes Motion",
    pipe_2_desc: "Codi estàtic Rust + feature flags",
    pipe_3_desc: "kurbo::BezPath + motor cubic-bezier",
    pipe_4_title: "La teva app nativa",
    feat_1_title: "Compilació única, zero anàlisi per fotograma",
    feat_1_desc:
      "Cada icona s'analitza una sola vegada a <code>kurbo::BezPath</code> amb el seu <em>bounding box</em> precalculat. Durant l'animació només s'avaluen matrius afins 2D i <code>kurbo::dash</code>.",
    feat_2_title: "Fidelitat real a Motion / CSS",
    feat_2_desc:
      "Admet <code>x</code>, <code>y</code>, <code>rotate</code>, <code>scale</code>, <code>scaleX/Y</code>, <code>skewX/Y</code>, <code>opacity</code>, <code>stroke-dashoffset</code>, <code>pathLength</code>, <code>times</code>, <code>delay</code> i orígens relatius al <em>viewBox</em> o <em>bbox</em>.",
    feat_3_title: "Feature flags granulars",
    feat_3_desc:
      "Activa només <code>lucide</code> (999) o <code>huge</code> (501) des de <code>Cargo.toml</code> per mantenir temps de compilació mínims (~3s per a tot el catàleg) i binaris lleugers.",
    lic_kicker: "Transparència legal",
    lic_title: "Llicències clares des del primer dia",
    lic_desc:
      'Tots els avisos upstream es conserven a <a class="inline-link" href="https://github.com/vguardiola/animateicons-rs/blob/main/LICENSE" target="_blank" rel="noreferrer"><code>LICENSE</code></a> i <a class="inline-link" href="https://github.com/vguardiola/animateicons-rs/blob/main/THIRD_PARTY_NOTICES.md" target="_blank" rel="noreferrer"><code>THIRD_PARTY_NOTICES.md</code></a>.',
    lic_1_desc:
      'Codi Rust del workspace i definicions d\'animacions portades d\'<a class="inline-link" href="https://github.com/Avijit07x/animateicons" target="_blank" rel="noreferrer"><code>Avijit07x/animateicons</code></a> (d\'Avijit Dey).',
    lic_2_desc:
      "Les 999 icones de Lucide (ISC + Feather MIT) i les 501 de Hugeicons Free (MIT) permeten ús comercial conservant l'atribució.",
    lic_3_badge: "Nota GUI",
    lic_3_title: "Backends opcionals",
    lic_3_desc:
      "<code>egui</code>, <code>iced</code> i <code>tiny-skia</code> són MIT/Apache-2.0/BSD-3. <code>gtk4</code> enllaça LGPL-2.1 i <code>slint</code> ofereix GPLv3, Royalty-Free o Comercial.",
    footer_credit:
      '<a class="inline-link" href="https://github.com/vguardiola/animateicons-rs" target="_blank" rel="noreferrer"><strong>animateicons-rs</strong></a> — Port natiu en Rust basat en <a class="inline-link" href="https://animateicons.in" target="_blank" rel="noreferrer">AnimateIcons</a> d\'Avijit Dey (<a class="inline-link" href="https://github.com/Avijit07x/animateicons" target="_blank" rel="noreferrer">GitHub</a>).',
    footer_upstream: "GitHub original",
    toast_copied: "Copiat",
  },
};

function t(key) {
  return TRANSLATIONS[state.lang]?.[key] ?? TRANSLATIONS.en[key] ?? key;
}

function detectInitialLang() {
  const candidates = [];
  try {
    const urlLang = new URLSearchParams(window.location.search).get("lang");
    if (urlLang) candidates.push(urlLang);
  } catch {}
  try {
    const saved = localStorage.getItem("lang");
    if (saved) candidates.push(saved);
  } catch {}
  if (Array.isArray(navigator.languages)) candidates.push(...navigator.languages);
  if (navigator.language) candidates.push(navigator.language);

  for (const raw of candidates) {
    const code = String(raw).toLowerCase().slice(0, 2);
    if (SUPPORTED_LANGS.has(code)) return code;
  }
  return "en";
}

function applyLanguage(lang, { persist = false } = {}) {
  const next = SUPPORTED_LANGS.has(lang) ? lang : "en";
  state.lang = next;
  document.documentElement.lang = next;
  document.title = t("meta_title");

  const metaDesc = document.querySelector('meta[name="description"]');
  if (metaDesc) metaDesc.setAttribute("content", t("meta_desc"));
  const ogTitle = document.querySelector('meta[property="og:title"]');
  if (ogTitle) ogTitle.setAttribute("content", t("meta_title"));
  const ogDesc = document.querySelector('meta[property="og:description"]');
  if (ogDesc) ogDesc.setAttribute("content", t("meta_desc"));

  for (const el of document.querySelectorAll("[data-i18n]")) {
    el.textContent = t(el.dataset.i18n);
  }
  for (const el of document.querySelectorAll("[data-i18n-html]")) {
    el.innerHTML = t(el.dataset.i18nHtml);
  }
  for (const el of document.querySelectorAll("[data-i18n-placeholder]")) {
    el.setAttribute("placeholder", t(el.dataset.i18nPlaceholder));
  }
  for (const el of document.querySelectorAll("[data-i18n-aria-label]")) {
    el.setAttribute("aria-label", t(el.dataset.i18nAriaLabel));
  }

  for (const btn of document.querySelectorAll(".lang-btn[data-lang]")) {
    btn.setAttribute("aria-pressed", String(btn.dataset.lang === next));
  }

  // Keep dynamic playground elements synchronized
  const countEl = document.getElementById("visible-count");
  if (countEl) countEl.textContent = String(state.visibleCount);
  if (loopToggle) {
    loopToggle.textContent = state.looping ? t("pg_pause_all") : t("pg_play_all");
  }
  for (const card of document.querySelectorAll(".icon-card[data-variant]")) {
    card.title = `${t("pg_card_title_prefix")} ${card.dataset.variant}`;
  }

  if (persist) {
    try {
      localStorage.setItem("lang", next);
    } catch {}
  }
}

function initLangSwitcher() {
  for (const btn of document.querySelectorAll(".lang-btn[data-lang]")) {
    btn.addEventListener("click", () => applyLanguage(btn.dataset.lang, { persist: true }));
  }
  window.addEventListener("storage", (e) => {
    if (e.key === "lang" && e.newValue && SUPPORTED_LANGS.has(e.newValue)) {
      applyLanguage(e.newValue, { persist: false });
    }
  });
}

function createSvgNode(spec, targets) {
  const el = document.createElementNS(SVG_NS, spec.tag);
  if (spec.d) el.setAttribute("d", spec.d);
  if (spec.cx !== undefined) el.setAttribute("cx", String(spec.cx));
  if (spec.cy !== undefined) el.setAttribute("cy", String(spec.cy));
  if (spec.r !== undefined) el.setAttribute("r", String(spec.r));
  if (spec.x !== undefined) el.setAttribute("x", String(spec.x));
  if (spec.y !== undefined) el.setAttribute("y", String(spec.y));
  if (spec.width !== undefined) el.setAttribute("width", String(spec.width));
  if (spec.height !== undefined) el.setAttribute("height", String(spec.height));
  if (spec.rx !== undefined) el.setAttribute("rx", String(spec.rx));
  if (spec.ry !== undefined) el.setAttribute("ry", String(spec.ry));
  if (spec.dasharray) {
    el.setAttribute("stroke-dasharray", String(spec.dasharray));
    el.setAttribute("stroke-dashoffset", "0");
  }
  if (spec.anim) {
    el.style.transformBox = spec.anim.origin && spec.anim.origin.includes("%") ? "fill-box" : "view-box";
    el.style.transformOrigin = spec.anim.origin || "center";
    targets.push({ el, anim: spec.anim });
  }
  if (spec.children) {
    for (const child of spec.children) {
      el.appendChild(createSvgNode(child, targets));
    }
  }
  return el;
}

function buildAnimatedSvg(iconDef, size, strokeWidth) {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("width", String(size));
  svg.setAttribute("height", String(size));
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", String(strokeWidth));
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");
  svg.setAttribute("aria-hidden", "true");

  const targets = [];
  if (iconDef.rootAnim) {
    svg.style.transformOrigin = iconDef.rootAnim.origin || "center";
    targets.push({ el: svg, anim: iconDef.rootAnim });
  }
  for (const node of iconDef.nodes) {
    svg.appendChild(createSvgNode(node, targets));
  }

  svg._targets = targets;
  return svg;
}

function playSvg(svg, durationScale = 1.0) {
  if (!svg || !svg._targets) return;
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduced) return;

  for (const { el, anim } of svg._targets) {
    const count = Math.max(
      anim.x?.length || 0,
      anim.y?.length || 0,
      anim.rotate?.length || 0,
      anim.scale?.length || 0,
      anim.scaleX?.length || 0,
      anim.scaleY?.length || 0,
      anim.skewX?.length || 0,
      anim.opacity?.length || 0,
      anim.dashoffset?.length || 0,
    );
    if (count < 2) continue;

    const frames = [];
    for (let i = 0; i < count; i++) {
      const frame = {};
      const parts = [];
      const pick = (arr, fallback) => (arr ? arr[Math.min(i, arr.length - 1)] : fallback);

      const x = pick(anim.x, 0);
      const y = pick(anim.y, 0);
      if (anim.x || anim.y) parts.push(`translate(${x}px, ${y}px)`);
      if (anim.rotate) parts.push(`rotate(${pick(anim.rotate, 0)}deg)`);
      if (anim.skewX) parts.push(`skewX(${pick(anim.skewX, 0)}deg)`);
      if (anim.scale) {
        const s = pick(anim.scale, 1);
        parts.push(`scale(${s})`);
      } else if (anim.scaleX || anim.scaleY) {
        parts.push(`scale(${pick(anim.scaleX, 1)}, ${pick(anim.scaleY, 1)})`);
      }
      if (parts.length) frame.transform = parts.join(" ");
      if (anim.opacity) frame.opacity = pick(anim.opacity, 1);
      if (anim.dashoffset) frame.strokeDashoffset = pick(anim.dashoffset, 0);
      if (anim.times && anim.times[i] !== undefined) frame.offset = anim.times[i];

      frames.push(frame);
    }

    el.getAnimations().forEach((a) => a.cancel());
    el.animate(frames, {
      duration: Math.max(80, (anim.dur || 0.7) * 1000 * durationScale),
      delay: (anim.delay || 0) * 1000 * durationScale,
      easing: EASE_MAP[anim.ease] || EASE_MAP.easeInOut,
      fill: "none",
    });
  }
}

// Mount static/hero inline icons
function mountInlineIcons() {
  for (const host of document.querySelectorAll("[data-icon]")) {
    const def = ICON_MAP.get(host.dataset.icon);
    if (!def) continue;
    const size = Number(host.dataset.size || 24);
    const svg = buildAnimatedSvg(def, size, 2);
    host.prepend(svg);
    const trigger = () => playSvg(svg, 1.0);
    host.addEventListener("mouseenter", trigger);
    host.addEventListener("focus", trigger);
    host.addEventListener("click", trigger);
  }
}

// Playground rendering
const gridEl = document.getElementById("playground-grid");
let playgroundSvgs = [];

function renderPlayground(query = "") {
  const q = query.trim().toLowerCase();
  const matches = ICONS.filter(
    (ic) => !q || ic.id.includes(q) || ic.variant.toLowerCase().includes(q) || ic.tags.includes(q),
  );

  gridEl.replaceChildren();
  playgroundSvgs = [];

  for (const ic of matches) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "icon-card";
    btn.dataset.variant = ic.variant;
    btn.title = `${t("pg_card_title_prefix")} ${ic.variant}`;

    const svg = buildAnimatedSvg(ic, state.size, state.strokeWidth);
    playgroundSvgs.push(svg);

    const label = document.createElement("span");
    label.className = "icon-card-name";
    label.textContent = ic.id;

    btn.append(svg, label);
    btn.addEventListener("mouseenter", () => playSvg(svg, state.durationScale));
    btn.addEventListener("focus", () => playSvg(svg, state.durationScale));
    btn.addEventListener("click", () => {
      playSvg(svg, state.durationScale);
      copyText(ic.variant);
    });

    gridEl.appendChild(btn);
  }

  state.visibleCount = matches.length;
  const countEl = document.getElementById("visible-count");
  if (countEl) countEl.textContent = String(matches.length);
}

// Controls
const searchInput = document.getElementById("icon-search");
const sizeSlider = document.getElementById("size-slider");
const speedSlider = document.getElementById("speed-slider");
const strokeSlider = document.getElementById("stroke-slider");
const sizeOut = document.getElementById("size-out");
const speedOut = document.getElementById("speed-out");
const strokeOut = document.getElementById("stroke-out");
const loopToggle = document.getElementById("loop-toggle");

searchInput?.addEventListener("input", (e) => renderPlayground(e.target.value));

sizeSlider?.addEventListener("input", (e) => {
  state.size = Number(e.target.value);
  sizeOut.textContent = `${state.size}px`;
  for (const svg of playgroundSvgs) {
    svg.setAttribute("width", String(state.size));
    svg.setAttribute("height", String(state.size));
  }
});

speedSlider?.addEventListener("input", (e) => {
  state.durationScale = Number(e.target.value);
  speedOut.textContent = `${state.durationScale.toFixed(1)}×`;
});

strokeSlider?.addEventListener("input", (e) => {
  state.strokeWidth = Number(e.target.value);
  strokeOut.textContent = state.strokeWidth.toFixed(1);
  for (const svg of playgroundSvgs) {
    svg.setAttribute("stroke-width", String(state.strokeWidth));
  }
});

function setLooping(enabled) {
  state.looping = enabled;
  loopToggle.textContent = enabled ? t("pg_pause_all") : t("pg_play_all");
  if (state.loopTimer) {
    clearInterval(state.loopTimer);
    state.loopTimer = null;
  }
  if (enabled) {
    const runBatch = () => {
      for (const svg of playgroundSvgs) playSvg(svg, state.durationScale);
    };
    runBatch();
    state.loopTimer = setInterval(runBatch, Math.round(1350 * state.durationScale));
  } else {
    for (const svg of playgroundSvgs) {
      if (!svg._targets) continue;
      for (const { el } of svg._targets) {
        el.getAnimations().forEach((a) => a.cancel());
      }
    }
  }
}

loopToggle?.addEventListener("click", () => setLooping(!state.looping));

// Accessible Tabs (Modern Web Guidance: selection follows focus + beforematch)
function initTabs() {
  const root = document.getElementById("framework-tabs");
  if (!root) return;
  const tabs = [...root.querySelectorAll('[role="tab"]')];
  const panels = [...root.querySelectorAll('[role="tabpanel"]')];

  function selectTab(selected, moveFocus = false) {
    tabs.forEach((tab, idx) => {
      const isSelected = tab === selected;
      tab.setAttribute("aria-selected", String(isSelected));
      tab.toggleAttribute("focusgroupstart", isSelected);
      tab.tabIndex = isSelected ? 0 : -1;

      const panel = panels[idx];
      if (panel) {
        if (isSelected) {
          panel.removeAttribute("hidden");
          panel.tabIndex = 0;
        } else {
          panel.setAttribute("hidden", "until-found");
          panel.removeAttribute("tabindex");
        }
      }
    });
    selected.scrollIntoView({ block: "nearest", inline: "nearest" });
    if (moveFocus) selected.focus();
  }

  tabs.forEach((tab, idx) => {
    tab.tabIndex = idx === 0 ? 0 : -1;
    tab.addEventListener("click", () => selectTab(tab));
    tab.addEventListener("keydown", (e) => {
      let next = null;
      if (e.key === "ArrowRight") next = tabs[(idx + 1) % tabs.length];
      else if (e.key === "ArrowLeft") next = tabs[(idx - 1 + tabs.length) % tabs.length];
      else if (e.key === "Home") next = tabs[0];
      else if (e.key === "End") next = tabs[tabs.length - 1];
      if (next) {
        e.preventDefault();
        selectTab(next, true);
      }
    });
  });

  panels.forEach((panel, idx) => {
    panel.addEventListener("beforematch", () => {
      if (tabs[idx]) selectTab(tabs[idx]);
    });
  });
}

// Two-state color-scheme toggle per Modern Web Guidance
function initThemeToggle() {
  const meta = document.querySelector('meta[name="color-scheme"]');
  const btn = document.getElementById("theme-toggle");
  if (!meta || !btn) return;

  const getSystem = () =>
    window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";

  const apply = (val) => {
    meta.content = val === "light" || val === "dark" ? val : "light dark";
  };

  btn.addEventListener("click", () => {
    let stored = null;
    try {
      stored = localStorage.getItem("color-scheme");
    } catch {}
    const rendered = stored === "light" || stored === "dark" ? stored : getSystem();
    const target = rendered === "dark" ? "light" : "dark";

    if (target === getSystem()) {
      try {
        localStorage.removeItem("color-scheme");
      } catch {}
      apply(null);
    } else {
      try {
        localStorage.setItem("color-scheme", target);
      } catch {}
      apply(target);
    }
  });

  window.addEventListener("storage", (e) => {
    if (e.key === "color-scheme") apply(e.newValue);
  });
}

// Copy buttons + toast
const toastEl = document.getElementById("toast");
let toastTimer = null;

function showToast(msg) {
  if (!toastEl) return;
  toastEl.textContent = msg;
  toastEl.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    toastEl.hidden = true;
  }, 2000);
}

async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    showToast(`${t("toast_copied")}: ${text}`);
  } catch {
    showToast(text);
  }
}

document.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-copy], [data-copy-target]");
  if (!btn) return;
  if (btn.dataset.copy) {
    copyText(btn.dataset.copy);
  } else if (btn.dataset.copyTarget) {
    const target = document.getElementById(btn.dataset.copyTarget);
    if (target) copyText(target.textContent.trim());
  }
});

// Boot
mountInlineIcons();
renderPlayground("");
initTabs();
initThemeToggle();
initLangSwitcher();
applyLanguage(detectInitialLang());
