// Preset "sicuro durante il gaming": programmi e servizi che si possono chiudere/fermare
// su (quasi) qualsiasi PC mentre si gioca. Non fanno parte della fotografia del .ps1
// (rules.rs): sono aggiunte Riviste per il motore Rust.
//
// Fonti: guide debloat Windows 11 per gaming (frozentweaks, gamerhardware, mobilestalk) +
// liste note di bloatware/background apps. Tutto reversibile: il Ripristino riapre i
// programmi chiusi e Advanced -> Servizi permette di tenere attivo un servizio.

/// Programmi/processi di contorno da chiudere durante il gaming (non elencati in rules.rs).
pub const SAFE_APPS: &[&str] = &[
    // comunicazione / chat d'ufficio (non Discord: serve per la voce in gioco)
    "teams",
    "ms-teams",
    "msteams",
    "teamsmsix",
    "skype",
    "skypehost",
    "slack",
    "zoom",
    // assistenti e app di sistema "di contorno"
    "cortana",
    "searchapp",
    "peopleexperiencehost",
    "yourphone",
    "onlinedrivestandaloneupdater",
    // cloud sync (si riattivano col Ripristino)
    "dropbox",
    "dropboxupdate",
    "googledrivefs",
    // utility e aggiornamenti di terzi
    "acrotray",
    "acrobat",
    "adobearm",
    "adobeupdateservice",
    "jusched",
    "ituneshelper",
    "itunes",
    "quicktimesystray",
    "microsoftofficeclicktorun",
    "officeclicktorun",
    // giochi/console preinstallati che ciucciucchiano risorse
    "solitaire",
    "microsoftsolitairecollection",
    "candycrushsaga",
    "candycrushsodasaga",
    "xboxapp",
    "xboxpcapp",
    "gamingapp",
];

/// Servizi Windows da fermare durante il gaming (in aggiunta a STOP_SERVICES / STOP_SERVICES_EXTRA).
/// I nomi con * sono pattern (vedi rules::like) come nel motore .ps1.
pub const SAFE_SERVICES: &[&str] = &[
    "SysMain",                    // prefetch / app preload
    "Fax",                        // fax
    "WalletService",              // Microsoft Wallet
    "RemoteRegistry",             // registro remoto
    "TermService",                // server Remote Desktop
    "SessionEnv",                 // Remote Desktop Configuration
    "UmRdpService",               // Remote Desktop redirector
    "TabletInputService",         // touch keyboard / handwriting
    "wisvc",                      // Windows Insider
    "SCPolicySvc",                // smart card removal policy
    "ScDeviceEnum",               // smart card enumeration
    "WPCSvc",                     // parental controls (Family Safety)
    "SensorService",              // sensori
    "SensorDataService",
    "SensrSvc",
    "workfolderssvc",             // Work Folders (enterprise)
    "MSiSCSI",                    // iSCSI initiator
    "seclogon",                   // Secondary Logon
    "WpnService",                 // push notifications
    "WpnUserSvc*",                // push notifications per utente
    "BcastDVRUserService*",       // Game DVR / registrazione in background per utente
];

/// Processi che non si toccano MAI: nemmeno con extra_kill, nemmeno in Bench, nemmeno da config.
/// Controllati prima di ogni altra regola in `is_denied()`.
pub const NEVER_KILL: &[&str] = &[
    "system",
    "registry",
    "memory compression",
    "smss",
    "csrss",
    "wininit",
    "winlogon",
    "services",
    "lsass",
    "lsaiso",
    "lsm",
    "dwm",
    "svchost",
    "fontdrvhost",
    "sihost",
    "einherjar",
];

/// Nomi critici che nemmeno extra_kill puo' chiudere (shell di Windows, sicurezza, il nostro
/// strumento e l'app stessa). Le utility di monitoraggio (aquasuite, HWiNFO, RTSS, Afterburner,
/// spacedesk, tailscale, NVIDIA, Discord, terminali) restano in DENY_NAMES: protette di default,
/// ma l'utente puo' chiuderle esplicitamente con extra_kill.
pub const HARD_DENY: &[&str] = &[
    "explorer",
    "shellhost",
    "startmenuexperiencehost",
    "shellexperiencehost",
    "textinputhost",
    "applicationframehost",
    "ctfmon",
    "runtimebroker",
    "dllhost",
    "taskhostw",
    "conhost",
    "searchprotocolhost",
    "securityhealthsystray",
    "securityhealthservice",
    "msmpeng",
    "nissrv",
    "mpdefendercoreservice",
    "smartscreen",
    "defenderaiplatformhost",
    "defendersessionhelper",
    "cua-driver",
    "xgamehelper",
    "ipf_helper",
    "telegramwidgethelper",
    "einherjar",
];
