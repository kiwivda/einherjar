const I18N = {
  it: {
    subtitle: "Gaming Mode", tabEasy: "Easy", tabAdv: "Advanced", tabLore: "Storia",
    obTitle: "Benvenuto in Einherjar",
    obIntro: "Einherjar chiude i programmi e i servizi che non servono prima di giocare (Kill 'em All, oppure Bench per i benchmark) e li rimette a posto dopo (Ripristino). Fermare i servizi di Windows richiede i diritti di amministratore: il pulsante in alto fa ripartire l'app elevata.",
    obStep2Title: "Cosa mettere in evidenza?",
    obStep2Text: "Questi sono i programmi del tuo PC che Einherjar non conosce ancora. Scegli quali vuoi avere come interruttori nella schermata Easy e, per ognuno, se in gaming va chiuso o tenuto. Puoi anche non scegliere nulla: lo deciderai dopo dalla tabella Advanced.",
    obNone: "Salta: non metto nulla in evidenza",
    obConfirm: "Salva e inizia",
    obNext: "Avanti",
    obSkipNote: "Puoi aggiungerli in qualunque momento con «+ aggiungi» nella riga degli interruttori.",
    obPicked: "in evidenza:",
    elevate: "Riavvia come amministratore",
    adminOk: "Amministratore", adminNo: "Non amministratore",
    processes: "Processi", ramFree: "RAM libera", version: "Versione",
    cardGaming: "Kill 'em All", cardGamingSub: "Chiude tutto il superfluo per giocare",
    cardBench: "Bench", cardBenchSub: "Chiude anche gli strumenti di misura",
    cardRestore: "Ripristino", cardRestoreSub: "Riapre app e servizi chiusi",
    dryRun: "Dry run (non chiude nulla)",
    running: "In corso...", done: "Completato",
    restoreNow: "Ripristina ora",
    bannerPending: "C'è un ripristino in sospeso (gaming/bench attivo dal ",
    pendingShort: "ripristino in sospeso dal",
    chipHint: "Clic per cambiare (salvato in config.json)",
    chipHintExtra: "Clic per togliere questa regola",
    chipKill: "chiudi", chipKeep: "tieni",
    chipDel: "Togli questo interruttore (e la sua regola)",
    chipAdd: "aggiungi", chipAddHint: "Metti un programma tra gli interruttori",
    chipAddPlaceholder: "nome processo (es. obs64)", chipAddOk: "ok",
    flagsTitle: "Interruttori",
    fOverlay: "Tieni NVIDIA Overlay", fHermes: "Tieni Hermes", fEdge: "Non chiudere Edge",
    fSteam: "Chiudi anche Steam", fStream: "Tieni Apollo/Sunshine",
    searchPh: "Cerca processo...", refresh: "Aggiorna",
    colName: "Nome", colClass: "Classe", colProc: "Proc", colMb: "MB", colPath: "Percorso", colAction: "Regola",
    actKill: "chiudi", actKeep: "tieni", actReset: "reset",
    clsKill: "chiudi", clsCond: "condizionale", clsKeep: "tieni", clsBench: "bench", clsManaged: "gestito", clsNew: "nuovo",
    svcLabel: "servizi da fermare:", svcLabelBench: "servizi (bench):",
    resBefore: "Processi prima", resAfter: "Processi dopo", resKilled: "Chiusi", resSvc: "Servizi fermi",
    resFreed: "Memoria liberata", resTime: "Tempo", resFree: "RAM libera prima → dopo",
    dryNote: "DRY-RUN: nessuna azione eseguita",
    restoredOk: "Ripristino completato", restoredApps: "App riaperte", restoredSvc: "Servizi riavviati",
    logPath: "Log",
    chipsTotal: "chiudi", chipsKeep: "tieni", chipsNew: "nuovi"
  },
  en: {
    subtitle: "Gaming Mode", tabEasy: "Easy", tabAdv: "Advanced", tabLore: "Lore",
    obTitle: "Welcome to Einherjar",
    obIntro: "Einherjar closes programs and services you don't need before gaming (Kill 'em All, or Bench for benchmarks) and puts them back afterwards (Restore). Stopping Windows services requires administrator rights: the button at the top relaunches the app elevated.",
    obStep2Title: "What should be highlighted?",
    obStep2Text: "These are the programs on this PC Einherjar doesn't know yet. Pick the ones you want as switches on the Easy screen and, for each, whether to close or keep them while gaming. You can also pick none: you'll decide later from the Advanced table.",
    obNone: "Skip: highlight nothing for now",
    obConfirm: "Save and start",
    obNext: "Next",
    obSkipNote: "You can add them any time with «+ add» in the switches row.",
    obPicked: "highlighted:",
    adminOk: "Administrator", adminNo: "Not administrator",
    processes: "Processes", ramFree: "Free RAM", version: "Version",
    cardGaming: "Kill 'em All", cardGamingSub: "Closes everything useless before gaming",
    cardBench: "Bench", cardBenchSub: "Also closes the measuring tools",
    cardRestore: "Restore", cardRestoreSub: "Reopens closed apps and services",
    dryRun: "Dry run (closes nothing)",
    running: "Running...", done: "Done",
    restoreNow: "Restore now",
    bannerPending: "Pending restore (gaming/bench active since ", pendingShort: "restore pending since",
    chipHint: "Click to toggle (saved in config.json)",
    chipHintExtra: "Click to remove this rule",
    chipKill: "close", chipKeep: "keep",
    chipDel: "Remove this switch (and its rule)",
    chipAdd: "add", chipAddHint: "Promote a program to the switches row",
    chipAddPlaceholder: "process name (e.g. obs64)", chipAddOk: "ok",
    flagsTitle: "Switches",
    fOverlay: "Keep NVIDIA Overlay", fHermes: "Keep Hermes", fEdge: "Do not close Edge",
    fSteam: "Close Steam too", fStream: "Keep Apollo/Sunshine",
    searchPh: "Search process...", refresh: "Refresh",
    colName: "Name", colClass: "Class", colProc: "Proc", colMb: "MB", colPath: "Path", colAction: "Rule",
    actKill: "close", actKeep: "keep", actReset: "reset",
    clsKill: "close", clsCond: "conditional", clsKeep: "keep", clsBench: "bench", clsManaged: "managed", clsNew: "new",
    svcLabel: "services to stop:", svcLabelBench: "services (bench):",
    resBefore: "Processes before", resAfter: "Processes after", resKilled: "Closed", resSvc: "Services stopped",
    resFreed: "Memory freed", resTime: "Time", resFree: "Free RAM before → after",
    dryNote: "DRY-RUN: nothing was executed",
    restoredOk: "Restore completed", restoredApps: "Apps reopened", restoredSvc: "Services restarted",
    logPath: "Log",
    chipsTotal: "close", chipsKeep: "keep", chipsNew: "new"
  }
};

let lang = "it";
let cfg = null;
let rows = [];
let view = "easy";
let busy = false;
let sys = null;
const T = () => I18N[lang];
const $ = (id) => document.getElementById(id);

function tr(key) { return (T()[key] ?? key); }

function applyLang() {
  document.documentElement.lang = lang;
  document.querySelectorAll("[data-i18n]").forEach(el => { el.textContent = tr(el.dataset.i18n); });
  document.querySelectorAll("[data-i18n-ph]").forEach(el => { el.placeholder = tr(el.dataset.i18nPh); });
  $("langBtn").textContent = lang.toUpperCase();
  renderBadge(); renderBanner(); renderChips(); renderResult(); renderRows();
  if (view === "lore") renderLore();
  if (!$("onboard").classList.contains("hidden")) obRender();
}

function renderBadge() {
  const b = $("adminBadge");
  if (!sys) return;
  b.className = "badge " + (sys.admin ? "ok" : "warn");
  b.textContent = sys.admin ? tr("adminOk") : tr("adminNo");
  $("elevBtn").classList.toggle("hidden", !!sys.admin);
}

function renderBanner() {
  const on = !!(sys && sys.state_active);
  const card = $("btnRestore");
  const meta = $("metaRestore");
  if (!card || !meta) return;
  card.classList.toggle("pending", on);
  // la card diventa essa stessa il ripristino: niente banner duplicato
  meta.textContent = on ? (tr("pendingShort") + " " + (sys.state_since || "").slice(0, 16).replace("T", " ")) : "";
}

function flagDefaults() {
  return { keep_overlay: true, keep_hermes: false, keep_edge: false, kill_steam: false, keep_streaming: false };
}

// La riga dei chip si costruisce cosi':
// 1) interruttori di base (solo se il software esiste su questo PC, o se il valore
//    e' stato cambiato dal default: cosi' un chip non sparisce se un'app e' chiusa)
// 2) interruttori scelti dall'utente (cfg.chips: on/off + x per rimuovere)
// 3) regole extra non promosse (chiudi/tieni nome, clic = via la regola)
// 4) "+" per aggiungere un programma a mano
function renderChips() {
  if (!cfg) { $("flagChips").innerHTML = ""; return; }
  const def = flagDefaults();
  const present = (sys && sys.flags_present) || [];
  const FLAGS = [
    ["keep_overlay", "fOverlay"],
    ["keep_hermes", "fHermes"],
    ["keep_edge", "fEdge"],
    ["kill_steam", "fSteam"],
    ["keep_streaming", "fStream"]
  ];
  const out = [];
  FLAGS.forEach(([key, label]) => {
    const on = !!cfg.flags[key];
    if (!present.includes(key) && on === def[key]) return;
    out.push(`<button class="chip chipbtn ${on ? "chip-on" : "chip-off"}" data-flag="${key}" title="${tr("chipHint")}">${tr(label)}: ${on ? "on" : "off"}</button>`);
  });
  const chips = cfg.chips || [];
  chips.forEach((c, i) => {
    const list = c.action === "keep" ? cfg.extra_keep : cfg.extra_kill;
    const on = list.includes(c.name);
    const label = (c.action === "keep" ? tr("chipKeep") : tr("chipKill")) + " " + c.name;
    out.push(`<span class="chipwrap"><button class="chip chipbtn ${on ? "chip-on" : "chip-off"}" data-uchip="${i}" title="${tr("chipHint")}">${label}: ${on ? "on" : "off"}</button><button class="chipx" data-udel="${i}" title="${tr("chipDel")}">✕</button></span>`);
  });
  const promoted = new Set(chips.map(c => c.action + ":" + c.name));
  cfg.extra_kill.forEach(n => {
    if (promoted.has("kill:" + n)) return;
    out.push(`<button class="chip chipbtn chip-extra" data-extra="kill:${n}" title="${tr("chipHintExtra")}">✕ ${tr("chipKill")} ${n}</button>`);
  });
  cfg.extra_keep.forEach(n => {
    if (promoted.has("keep:" + n)) return;
    out.push(`<button class="chip chipbtn chip-extra" data-extra="keep:${n}" title="${tr("chipHintExtra")}">✕ ${tr("chipKeep")} ${n}</button>`);
  });
  out.push(`<button class="chip chipbtn chip-add" id="chipAdd" title="${tr("chipAddHint")}">+ ${tr("chipAdd")}</button>`);
  $("flagChips").innerHTML = out.join("");
}

function addChipPressed() {
  const cur = document.getElementById("chipForm");
  if (cur) { cur.remove(); return; }
  const ensure = rows && rows.length ? Promise.resolve() : refreshRows();
  ensure.then(() => {
    const names = Array.from(new Set((rows || []).map(r => r.name))).sort();
    const dl = document.createElement("datalist");
    dl.id = "procNames";
    dl.innerHTML = names.map(n => `<option value="${n}"></option>`).join("");
    const wrap = document.createElement("span");
    wrap.id = "chipForm";
    wrap.className = "chipform";
    wrap.innerHTML = `
      <input id="chipNewName" class="chipinput" list="procNames" placeholder="${tr("chipAddPlaceholder")}" />
      <select id="chipNewAction" class="chipinput">
        <option value="kill">${tr("chipKill")}</option>
        <option value="keep">${tr("chipKeep")}</option>
      </select>
      <button id="chipNewOk" class="btn small primary">${tr("chipAddOk")}</button>`;
    wrap.appendChild(dl);
    $("flagChips").appendChild(wrap);
    $("chipNewName").focus();
    const commit = async () => {
      const name = ($("chipNewName").value || "").trim().toLowerCase().replace(/\.exe$/, "");
      const action = $("chipNewAction").value === "keep" ? "keep" : "kill";
      if (!name) return;
      cfg.chips = cfg.chips || [];
      const ex = cfg.chips.find(c => c.name === name);
      if (ex) ex.action = action; else cfg.chips.push({ name, action });
      // attiva la regola
      cfg.extra_kill = cfg.extra_kill.filter(x => x !== name);
      cfg.extra_keep = cfg.extra_keep.filter(x => x !== name);
      if (action === "kill") cfg.extra_kill.push(name); else cfg.extra_keep.push(name);
      await saveCfg();
      renderChips();
      if (view === "adv") refreshRows();
    };
    $("chipNewOk").addEventListener("click", commit);
    $("chipNewName").addEventListener("keydown", (e) => { if (e.key === "Enter") commit(); });
  });
}

function toggleChip(btn) {
  if (!cfg) return;
  cfg.chips = cfg.chips || [];
  const toggleIn = (arr, name) => (arr.includes(name) ? arr.filter(x => x !== name) : arr.concat([name]));
  if (btn.dataset.flag) {
    cfg.flags[btn.dataset.flag] = !cfg.flags[btn.dataset.flag];
  } else if (btn.id === "chipAdd") {
    addChipPressed();
    return;
  } else if (btn.dataset.uchip !== undefined) {
    const c = cfg.chips[Number(btn.dataset.uchip)];
    if (!c) return;
    if (c.action === "keep") cfg.extra_keep = toggleIn(cfg.extra_keep, c.name);
    else cfg.extra_kill = toggleIn(cfg.extra_kill, c.name);
  } else if (btn.dataset.udel !== undefined) {
    const idx = Number(btn.dataset.udel);
    const c = cfg.chips[idx];
    if (!c) return;
    cfg.chips.splice(idx, 1);
    cfg.extra_kill = cfg.extra_kill.filter(x => x !== c.name);
    cfg.extra_keep = cfg.extra_keep.filter(x => x !== c.name);
  } else if (btn.dataset.extra) {
    const [kind, ...rest] = btn.dataset.extra.split(":");
    const name = rest.join(":");
    if (kind === "kill") cfg.extra_kill = cfg.extra_kill.filter(x => x !== name);
    if (kind === "keep") cfg.extra_keep = cfg.extra_keep.filter(x => x !== name);
  } else return;
  saveCfg().then(() => {
    applyCfgToInputs();
    renderChips();
    if (view === "adv") refreshRows();
  });
}

function clsBadge(c) {
  const map = { kill: "clsKill", cond: "clsCond", keep: "clsKeep", bench: "clsBench", managed: "clsManaged", new: "clsNew" };
  return `<span class="badge-cls cls-${c}">${tr(map[c] || "clsNew")}</span>`;
}

function rowActions(name) {
  const inKill = cfg.extra_kill.includes(name);
  const inKeep = cfg.extra_keep.includes(name);
  return { inKill, inKeep };
}

function renderRows() {
  const q = ($("search").value || "").toLowerCase();
  const tb = $("tbody");
  const list = rows.filter(r => !q || r.name.includes(q) || (r.path || "").toLowerCase().includes(q));
  tb.innerHTML = list.map(r => {
    const { inKill, inKeep } = rowActions(r.name);
    let act = "";
    if (inKill) act = `<button class="btn small" data-act="reset" data-name="${r.name}">${tr("actReset")}</button>`;
    else if (inKeep) act = `<button class="btn small" data-act="reset" data-name="${r.name}">${tr("actReset")}</button>`;
    else if (r.class === "kill" || r.class === "cond") act = `<button class="btn small" data-act="keep" data-name="${r.name}">${tr("actKeep")}</button>`;
    else act = `<button class="btn small" data-act="kill" data-name="${r.name}">${tr("actKill")}</button>`;
    return `<tr>
      <td>${r.name}${inKill ? " *" : ""}${inKeep ? " †" : ""}</td>
      <td>${clsBadge(r.class)}</td>
      <td class="num">${r.count}</td>
      <td class="num">${r.mb}</td>
      <td class="path" title="${(r.path || "").replace(/"/g, "&quot;")}">${r.path || ""}</td>
      <td>${act}</td>
    </tr>`;
  }).join("");
  // conteggi
  const counts = { kill: 0, keep: 0, new: 0 };
  rows.forEach(r => { if (counts[r.class] !== undefined) counts[r.class]++; });
  $("classCounts").innerHTML = `<span class="chip">${counts.kill} ${tr("chipsTotal")}</span><span class="chip">${counts.keep} ${tr("chipsKeep")}</span><span class="chip">${counts.new} ${tr("chipsNew")}</span>`;
}

async function refreshRows() {
  try {
    rows = await window.__TAURI__.core.invoke("classify");
    renderRows();
  } catch (e) { console.error(e); }
}

async function refreshStats() {
  try {
    sys = await window.__TAURI__.core.invoke("system_state");
    $("stProc").textContent = sys.processes;
    $("stRam").textContent = (sys.ram_free_mb / 1024).toFixed(1) + " / " + (sys.ram_total_mb / 1024).toFixed(1) + " GB";
    $("footVer").textContent = "v" + sys.version;
    $("paths").textContent = sys.data_dir;
    renderBadge();
    renderBanner();
    if (!document.getElementById("chipForm")) renderChips();
  } catch (e) { console.error(e); }
}

async function refreshSvcs() {
  try {
    const bench = false;
    const list = await window.__TAURI__.core.invoke("service_plan", { bench });
    $("svcCount").textContent = `${tr("svcLabel")} ${list.length}`;
  } catch (e) {}
}

function setView(v) {
  view = v;
  $("viewEasy").classList.toggle("hidden", v !== "easy");
  $("viewAdv").classList.toggle("hidden", v !== "adv");
  $("viewLore").classList.toggle("hidden", v !== "lore");
  $("tabEasy").classList.toggle("active", v === "easy");
  $("tabAdv").classList.toggle("active", v === "adv");
  $("tabLore").classList.toggle("active", v === "lore");
  if (v === "adv") refreshRows();
  if (v === "lore") renderLore();
}

// ---------------------------------------------------------------- LORE
const LORE = {
  it: {
    title: "Gli Einherjar",
    sub: "Coloro che ogni sera cadono, e ogni mattina risorgono.",
    pages: [
      { img: "lore/01_choosing.webp", title: "I prescelti",
        text: "Einherjar, in norreno antico: einn («uno», «solo») e herr («esercito»): «coloro che combattono da soli», o «l'esercito di uno». Sono i guerrieri caduti in battaglia che Odino sceglie per sé. Nella Grímnismál è Odino stesso a dirlo: ogni giorno sceglie i caduti e li manda a Valhalla; metà dei morti va a Valhalla, l'altra metà a Fólkvangr, il campo di Freyja. A portarli via dal campo scendono le valchirie, «colei che sceglie i morti»: le vedi nell'illustrazione, sopra il fumo e gli scudi spezzati, con Odino alle spalle." },
      { img: "lore/02_valhalla.webp", title: "La sala dei caduti",
        text: "A Valhalla gli einherjar vivono una giornata che si ripete identica. Ogni mattina indossano l'armatura, escono nel cortile e si battono gli uni contro gli altri finché cadono. Alla sera risorgono tutti interi, e comincia il banchetto: Andhrímnir cuoce ogni notte il cinghiale Sæhrímnir, che rinasce ogni mattina; la capra Heiðrún, appoggiata al muro della sala, versa idromele dai suoi corni, e le valchirie servono da bere. Il soffitto è fitto di scudi dorati, come nella seconda tavola." },
      { img: "lore/03_dawn.webp", title: "Alba e Ragnarök",
        text: "Valhalla ha 540 porte, e da ognuna usciranno 800 einherjar il giorno in cui squillerà il Gjallarhorn: marceranno con Odino sul campo di Vígríðr, contro il lupo Fenrir e i giganti. Ma il loro ufficio quotidiano è un altro, e più quieto: dimostrare che cadere e rialzarsi è un ciclo, non una sconfitta. È per questo che il programma porta il loro nome." }
    ],
    closing: "E adesso guarda cosa fa Einherjar sul tuo PC: ogni sera tu premi «Kill 'em All» e i processi inutili cadono; ogni mattina il «Ripristino» li chiama di nuovo in piedi, e il banchetto ricomincia. L'applicazione fa ai processi quello che gli einherjar fanno a Valhalla: li manda a terra, e li fa risorgere.",
    sources: "Fonti: Grímnismál 18–19, 23 · Vafþrúðnismál 51 · Gylfaginning 20–21, 36–41 (Edda poetica e Edda in prosa). Illustrazioni generate in locale con FLUX.2 Klein."
  },
  en: {
    title: "The Einherjar",
    sub: "Those who fall every evening, and rise again every morning.",
    pages: [
      { img: "lore/01_choosing.webp", title: "The chosen",
        text: "Einherjar, in Old Norse: einn (‘one’, ‘alone’) and herr (‘army’): ‘those who fight alone’, or ‘the army of one’. They are the warriors fallen in battle whom Odin chooses for himself. In Grímnismál Odin says it himself: every day he chooses the slain and sends them to Valhalla; half of the dead go to Valhalla, the other half to Fólkvangr, Freyja’s field. The valkyries — ‘she who chooses the slain’ — come down to the battlefield to carry them away: you can see them in the illustration, above the smoke and broken shields, with Odin behind." },
      { img: "lore/02_valhalla.webp", title: "The hall of the slain",
        text: "In Valhalla the einherjar live one identical day, over and over. Every morning they put on their armour, walk into the courtyard and fight each other until they fall. Every evening they rise whole again and the feast begins: Andhrímnir cooks the boar Sæhrímnir each night, and it is reborn each morning; the goat Heiðrún, standing by the wall of the hall, pours mead from her horns, and the valkyries serve the drink. The rafters are covered with golden shields, as in the second plate." },
      { img: "lore/03_dawn.webp", title: "Dawn and Ragnarök",
        text: "Valhalla has 540 doors, and out of each will come 800 einherjar on the day the Gjallarhorn sounds: they will march with Odin onto the field of Vígríðr, against the wolf Fenrir and the giants. But their daily office is another one, and quieter: to show that falling and rising again is a cycle, not a defeat. That is why this program carries their name." }
    ],
    closing: "Now look at what Einherjar does on your PC: every evening you press ‘Kill ’em All’ and the useless processes fall; every morning ‘Restore’ calls them back to their feet, and the feast begins again. The app does to processes what the einherjar do in Valhalla: it lays them down, and makes them rise again.",
    sources: "Sources: Grímnismál 18–19, 23 · Vafþrúðnismál 51 · Gylfaginning 20–21, 36–41 (Poetic Edda and Prose Edda). Illustrations generated locally with FLUX.2 Klein."
  }
};

function renderLore() {
  const L = LORE[lang] || LORE.it;
  const pages = L.pages.map(p => `
    <article class="lore-page">
      <img src="${p.img}" alt="" />
      <h3>${p.title}</h3>
      <p>${p.text}</p>
    </article>`).join("");
  $("loreBody").innerHTML = `
    <div class="lore-hero">
      <img src="${L.pages[0].img}" alt="" />
      <div class="lore-hero-txt">
        <h2>${L.title}</h2>
        <p>${L.sub}</p>
      </div>
    </div>
    ${pages}
    <div class="lore-closing">${L.closing}</div>
    <div class="lore-sources">${L.sources}</div>`;
}

// ---------------------------------------------------------------- ONBOARDING
let obStep = 0;

function showOnboard() {
  obStep = 0;
  $("onboard").classList.remove("hidden");
  obRender();
}

function obRender() {
  const box = $("obBox");
  if (obStep === 0) {
    box.innerHTML = `
      <div class="ob-step">
        <div class="ob-head"><img src="logo.png" class="ob-logo" alt="" /><h2>${tr("obTitle")}</h2></div>
        <p>${tr("obIntro")}</p>
        <div class="ob-actions">
          <button id="obNext" class="btn primary">${tr("obNext")} →</button>
        </div>
      </div>`;
    $("obNext").addEventListener("click", () => { obStep = 1; obRender(); });
    return;
  }
  // step 1: scelta dei programmi in evidenza
  const build = () => {
    let cand = (rows || []).filter(r => r.class === "new").slice(0, 40);
    if (!cand.length) {
      // PC gia' classificato: offri le app che verrebbero comunque chiuse/condizionali
      cand = (rows || []).filter(r => ["kill", "cond", "bench"].includes(r.class)).slice(0, 30);
    }
    const list = cand.length
      ? cand.map(r => `<div class="ob-row">
          <label class="ob-chk"><input type="checkbox" data-ob-name="${r.name}" /> <span>${r.name}</span>
          <span class="ob-meta">${r.mb} MB${r.count > 1 ? " · " + r.count + "x" : ""}</span></label>
          <select class="ob-act" data-ob-act="${r.name}">
            <option value="kill">${tr("chipKill")}</option>
            <option value="keep">${tr("chipKeep")}</option>
          </select>
        </div>`).join("")
      : `<p class="ob-empty">—</p>`;
    box.innerHTML = `
      <div class="ob-step">
        <h2>${tr("obStep2Title")}</h2>
        <p>${tr("obStep2Text")}</p>
        <div class="ob-list">${list}</div>
        <div class="ob-row ob-addrow">
          <input id="obAddName" class="ob-input" placeholder="${tr("chipAddPlaceholder")}" />
          <select id="obAddAct" class="ob-act">
            <option value="kill">${tr("chipKill")}</option>
            <option value="keep">${tr("chipKeep")}</option>
          </select>
        </div>
        <div class="ob-actions">
          <button id="obSkip" class="btn">${tr("obNone")}</button>
          <button id="obSave" class="btn primary">${tr("obConfirm")}</button>
        </div>
        <p class="ob-note">${tr("obSkipNote")}</p>
      </div>`;
    $("obSkip").addEventListener("click", finishOnboard);
    $("obSave").addEventListener("click", () => {
      const picked = {};
      box.querySelectorAll("input[data-ob-name]:checked").forEach(cb => {
        const name = cb.dataset.obName;
        const sel = box.querySelector(`select[data-ob-act="${name}"]`);
        picked[name] = sel ? sel.value : "kill";
      });
      const manual = ($("obAddName").value || "").trim().toLowerCase().replace(/\.exe$/, "");
      if (manual) picked[manual] = $("obAddAct").value === "keep" ? "keep" : "kill";
      finishOnboard(picked);
    });
  };
  if (rows && rows.length) build(); else refreshRows().then(build);
}

function finishOnboard(picked) {
  cfg.chips = cfg.chips || [];
  Object.keys(picked || {}).forEach(name => {
    const action = picked[name] === "keep" ? "keep" : "kill";
    const ex = cfg.chips.find(c => c.name === name);
    if (ex) ex.action = action; else cfg.chips.push({ name, action });
    cfg.extra_kill = cfg.extra_kill.filter(x => x !== name);
    cfg.extra_keep = cfg.extra_keep.filter(x => x !== name);
    if (action === "kill") cfg.extra_kill.push(name); else cfg.extra_keep.push(name);
  });
  cfg.onboarded = true;
  $("onboard").classList.add("hidden");
  saveCfg().then(() => { renderChips(); if (view === "adv") refreshRows(); });
}

function pushLog(line) {
  const el = $("pLog");
  el.textContent += (el.textContent ? "\n" : "") + line;
  el.scrollTop = el.scrollHeight;
}

async function saveCfg() {
  try { cfg = await window.__TAURI__.core.invoke("set_config", { cfg }); } catch (e) {}
  renderChips();
}

function finishBar(label) {
  $("pFill").style.width = "100%";
  $("pPct").textContent = "100%";
  $("pPhase").textContent = label || "done";
  $("pCur").textContent = "Completato";
  $("pTime").textContent = "";
}

function setBusy(b) {
  busy = b;
  ["btnGaming", "btnBench", "btnRestore"].forEach(id => { if ($(id)) $(id).disabled = b; });
}

function showProgress(show) {
  $("progress").classList.toggle("hidden", !show);
  if (show) { $("pLog").textContent = ""; $("pFill").style.width = "0%"; $("pPct").textContent = "0%"; }
}

async function doRun(mode) {
  if (busy) return;
  const dry = $("chkDry").checked;
  setBusy(true); showProgress(true); $("result").classList.add("hidden");
  window.__lastResult = null;
  try {
    const s = await window.__TAURI__.core.invoke("run_mode", { mode, dryRun: dry });
    window.__lastResult = { kind: "run", data: s };
    finishBar(lang === "it" ? "fatto" : "done");
    renderResult();
    await refreshStats();
  } catch (e) { pushLog("ERRORE: " + e); }
  setBusy(false);
  refreshRows(); refreshSvcs();
}

async function doRestore() {
  if (busy) return;
  const dry = $("chkDry").checked;
  setBusy(true); showProgress(true); $("result").classList.add("hidden");
  try {
    const o = await window.__TAURI__.core.invoke("restore_now", { dryRun: dry });
    window.__lastResult = { kind: "restore", data: o };
    finishBar(lang === "it" ? "fatto" : "done");
    renderResult();
    await refreshStats();
  } catch (e) { pushLog("ERRORE: " + e); }
  setBusy(false);
  refreshRows();
}

function renderResult() {
  const box = $("result");
  const r = window.__lastResult;
  if (!r) { box.classList.add("hidden"); return; }
  box.classList.remove("hidden");
  if (r.kind === "run") {
    const s = r.data;
    box.innerHTML = `
      <div class="cell"><div class="k">${tr("resBefore")} → ${tr("resAfter")}</div><div class="v">${s.before_count} → ${s.after_count}</div></div>
      <div class="cell"><div class="k">${tr("resKilled")}</div><div class="v">${s.killed} (${s.services} ${tr("resSvc").toLowerCase()})</div></div>
      <div class="cell"><div class="k">${tr("resFreed")}</div><div class="v">${(s.freed_mb / 1024).toFixed(1)} GB</div></div>
      <div class="cell"><div class="k">${tr("resTime")}</div><div class="v">${s.elapsed_s}s</div></div>
      <div class="wide">${tr("resFree")}: ${(s.before_free_mb / 1024).toFixed(1)} → ${(s.after_free_mb / 1024).toFixed(1)} GB · ${tr("logPath")}: ${s.log_path}${s.dry_run ? " · " + tr("dryNote") : ""}${cfg && cfg.flags.keep_hermes ? " · Hermes tenuto (flag)" : ""}</div>`;
  } else {
    const o = r.data;
    box.innerHTML = `
      <div class="cell"><div class="k">${tr("restoredOk")}</div><div class="v">${o.dry_run ? "DRY-RUN" : "OK"}</div></div>
      <div class="cell"><div class="k">${tr("restoredSvc")}</div><div class="v">${o.services_ok.length}</div></div>
      <div class="cell"><div class="k">${tr("restoredApps")}</div><div class="v">${o.apps.length}</div></div>
      <div class="cell"><div class="k">${tr("resTime")}</div><div class="v">${o.elapsed_s}s</div></div>
      <div class="wide">${o.source}${o.services_warn.length ? " · warn: " + o.services_warn.join(", ") : ""}${o.hermes.length ? " · hermes: " + o.hermes.join(", ") : ""}</div>`;
  }
}

async function boot() {
  try { cfg = await window.__TAURI__.core.invoke("get_config"); } catch (e) { cfg = null; }
  if (!cfg) cfg = { lang: "it", flags: { keep_overlay: true, keep_hermes: false, keep_edge: false, kill_steam: false, keep_streaming: false }, extra_kill: [], extra_keep: [] };
  lang = cfg.lang || "it";
  applyLang();
  await refreshStats();
  refreshSvcs();
  applyCfgToInputs();

  try {
    await window.__TAURI__.event.listen("progress", (ev) => {
      const p = ev.payload;
      if (p.line) pushLog(p.line);
      else pushLog(`[${p.pct}%] ${p.phase} ${p.current} (${p.elapsed}s)`);
      $("pPhase").textContent = p.phase;
      $("pPct").textContent = p.pct + "%";
      $("pTime").textContent = p.elapsed + "s";
      $("pFill").style.width = Math.max(0, Math.min(100, p.pct)) + "%";
      $("pCur").textContent = p.current;
    });
  } catch (e) {}

  $("langBtn").addEventListener("click", async () => {
    lang = lang === "it" ? "en" : "it";
    if (cfg) { cfg.lang = lang; await saveCfg(); }
    applyLang(); renderResult();
  });
  $("tabEasy").addEventListener("click", () => setView("easy"));
  $("tabAdv").addEventListener("click", () => setView("adv"));
  $("tabLore").addEventListener("click", () => setView("lore"));
  $("btnGaming").addEventListener("click", () => doRun("gaming"));
  $("btnBench").addEventListener("click", () => doRun("bench"));
  $("btnRestore").addEventListener("click", () => doRestore());
  $("btnRefresh").addEventListener("click", refreshRows);
  $("search").addEventListener("input", renderRows);
  $("flagChips").addEventListener("click", (e) => {
    const b = e.target.closest("button.chipbtn, button.chipx");
    if (b && !b.closest("#chipForm")) toggleChip(b);
  });

  document.querySelectorAll("#fOverlay,#fHermes,#fEdge,#fSteam,#fStream").forEach(el => {
    el.addEventListener("change", async () => {
      cfg.flags.keep_overlay = $("fOverlay").checked;
      cfg.flags.keep_hermes = $("fHermes").checked;
      cfg.flags.keep_edge = $("fEdge").checked;
      cfg.flags.kill_steam = $("fSteam").checked;
      cfg.flags.keep_streaming = $("fStream").checked;
      await saveCfg();
      refreshRows(); renderChips();
    });
  });

  $("tbody").addEventListener("click", async (e) => {
    const b = e.target.closest("button[data-act]");
    if (!b) return;
    const name = b.dataset.name, act = b.dataset.act;
    const drop = (arr) => arr.filter(x => x !== name);
    cfg.extra_kill = drop(cfg.extra_kill);
    cfg.extra_keep = drop(cfg.extra_keep);
    if (act === "keep") cfg.extra_keep.push(name);
    if (act === "kill") cfg.extra_kill.push(name);
    await saveCfg();
    await refreshRows();
  });

  $("elevBtn").addEventListener("click", async () => {
    try { await window.__TAURI__.core.invoke("relaunch_admin"); } catch (e) {}
  });

  setInterval(refreshStats, 5000);

  if (cfg && !cfg.onboarded) showOnboard();
}

function applyCfgToInputs() {
  if (!cfg) return;
  $("fOverlay").checked = !!cfg.flags.keep_overlay;
  $("fHermes").checked = !!cfg.flags.keep_hermes;
  $("fEdge").checked = !!cfg.flags.keep_edge;
  $("fSteam").checked = !!cfg.flags.kill_steam;
  $("fStream").checked = !!cfg.flags.keep_streaming;
}

window.addEventListener("DOMContentLoaded", boot);
