// GENERATO da G:\Desktop\GamingMode\gaming-mode.ps1 - non modificare a mano:
// e' la fotografia delle liste del motore PowerShell (parita' di comportamento).

/// Processi mai da toccare
pub const DENY_NAMES: &[&str] = &[
    "system",
    "idle",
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
    "svchost",
    "dwm",
    "explorer",
    "fontdrvhost",
    "sihost",
    "shellhost",
    "taskhostw",
    "ctfmon",
    "conhost",
    "dllhost",
    "runtimebroker",
    "wudfhost",
    "startmenuexperiencehost",
    "shellexperiencehost",
    "textinputhost",
    "applicationframehost",
    "securityhealthsystray",
    "securityhealthservice",
    "msmpeng",
    "nissrv",
    "mpdefendercoreservice",
    "smartscreen",
    "defenderaiplatformhost",
    "defendersessionhelper",
    "winlogon",
    "backgroundtaskhost",
    "useroobebroker",
    "searchprotocolhost",
    "rundll32",
    "filecoauth",
    "identity_helper",
    "xgamehelper",
    "ipf_helper",
    "cua-driver",
    "telegramwidgethelper",
    "presentmon-2.3.1-x64-dlss4",
    "head",
    "sleep",
    "grep",
    "find",
    "tail",
    "cat",
    "ls",
    "tr",
    "cut",
    "wc",
    "spacedeskservicetray",
    "spacedeskservice",
    "aquasuite",
    "aquacomputerservice",
    "aquacomputerservicehelper",
    "aquacomputer service",
    "hwinfo64",
    "hwinfo",
    "msiafterburner",
    "rtss",
    "rtsshooksloader64",
    "presentmondataprovider",
    "tailscale-ipn",
    "tailscaled",
    "tailscale",
    "nvdisplay.container",
    "nvcontainer",
    "nvsphelper64",
    "nvagent",
    "nvcontainerlocalsystem",
    "nvdisplay.containerlocalsystem",
    "nvidia app",
    "gameinputredistservice",
    "gameinputrawinputproxy",
    "xboxservice",
    "gamingservices",
    "gamingservicesnet",
    "discord",
    "teamspeak",
    "mumble",
    "powershell",
    "pwsh",
    "cmd",
    "bash",
    "wt",
    "windowsterminal",
    "openconsole",
    "einherjar",
];
/// App da chiudere in Gaming e Bench
pub const KILL_APPS: &[&str] = &[
    "bitwarden",
    "unigetui",
    "onedrive",
    "onedrive.sync.service",
    "dsatray",
    "adobenotificationclient",
    "crossdeviceservice",
    "crossdeviceresume",
    "phoneexperiencehost",
    "olkbg",
    "microsoftstartfeedprovider",
    "widgetservice",
    "widgetboard",
    "windowspackagemanagerserver",
    "searchhost",
    "tabtip",
    "lockapp",
    "backupsystemtray",
    "puretype",
    "javaw",
    "upsms",
    "lgcalibrationschedulerhelper",
    "displaycal-apply-profiles",
    "copilot",
    "appactions",
    "snippingtool",
    "telegram",
    "telegramwidgethelper",
    "desktop_proxy",
];
/// Chiusura gentile prima del kill
pub const KILL_GRACEFUL: &[&str] = &[
    "bitwarden",
    "onedrive",
    "unigetui",
    "backupsystemtray",
    "steam",
    "msedge",
    "telegram",
];
/// Non riaperti dal restore
pub const NO_RESTART: &[&str] = &[
    "msedgewebview2",
    "widgetservice",
    "widgetboard",
    "searchhost",
    "tabtip",
    "lockapp",
    "olkbg",
    "phoneexperiencehost",
    "crossdeviceservice",
    "crossdeviceresume",
    "microsoftstartfeedprovider",
    "windowspackagemanagerserver",
    "docker desktop",
    "com.docker.backend",
    "com.docker.build",
    "docker",
    "docker-agent",
    "vpnkit",
    "hermes",
    "node",
    "python",
    "python3",
    "cmd",
    "bash",
    "conhost",
    "wsl",
    "wslhost",
    "wslrelay",
    "msrdc",
    "wscript",
    "uv",
    "uvx",
    "mcp-for-blender",
    "msedge",
    "searchhost",
    "appactions",
    "displaycal-apply-profiles",
    "lgcalibrationschedulerhelper",
    "telegramwidgethelper",
    "desktop_proxy",
];
/// Servizi da fermare
pub const STOP_SERVICES: &[&str] = &[
    "AdobeUpdateService",
    "AorusLcdService",
    "ApolloService",
    "ClickToRunSvc",
    "DiagTrack",
    "DSAService",
    "DSAUpdateService",
    "EasyTuneEngineService",
    "FileSyncHelper",
    "HasleoBackupSuiteService",
    "LG Calibration Studio Service",
    "OnScreen Control Control Service",
    "Spooler",
    "TrkWks",
    "WSearch",
    "UsoSvc",
    "ipfsvc",
    "jhi_service",
    "PcaSvc",
    "InventorySvc",
    "lfsvc",
    "SSDPSRV",
    "VirtualDesktop.Service.exe",
    "whesvc",
    "WSAIFabricSvc",
    "cbdhsvc*",
    "CDPUserSvc*",
    "UdkUserSvc*",
    "PenService*",
    "NPSMSvc*",
];
/// Telemetria, stampa, diagnostica
pub const STOP_SERVICES_EXTRA: &[&str] = &[
    "DiagTrack",
    "dptftcs",
    "WerSvc",
    "DPS",
    "WdiServiceHost",
    "WdiSystemHost",
    "diagsvc",
    "dmwappushservice",
    "DusmSvc",
    "InventorySvc",
    "PcaSvc",
    "whesvc",
    "WSAIFabricSvc",
    "Spooler",
    "PrintNotify",
    "PrintScanBrokerService",
    "PrintDeviceConfigurationService",
    "PrintWorkflowUserSvc*",
    "StiSvc",
    "TapiSrv",
    "PhoneSvc",
    "RmSvc",
    "SharedAccess",
    "NcaSvc",
    "icssvc",
    "WMPNetworkSvc",
    "DoSvc",
    "BITS",
    "wuauserv",
    "SDRSVC",
    "MapsBroker",
    "SEMgrSvc",
    "RetailDemo",
    "SCardSvr",
    "WbioSrvc",
    "OneSyncSvc*",
    "CDPSvc",
    "FDResPub",
    "fdPHost",
    "upnphost",
    "SSDPSRV",
    "QWAVE",
    "ALG",
    "WMIRegistrationService",
    "ELANFPService",
    "vmcompute",
    "hns",
];
/// Extra Bench
pub const BENCH_TARGETS: &[&str] = &[
    "aquasuite",
    "aquacomputerservicehelper",
    "aquacomputerservice",
    "hwinfo64",
    "hwinfo",
    "msiafterburner",
    "rtss",
    "rtsshooksloader64",
    "presentmondataprovider",
    "nvdisplay.container",
    "nvcontainer",
    "nvsphelper64",
    "nvagent",
    "gameinputredistservice",
    "gameinputrawinputproxy",
];
/// Servizi extra Bench
pub const BENCH_SERVICES: &[&str] = &[
    "Aqua Computer Service",
    "NvContainerLocalSystem",
    "NVDisplay.ContainerLocalSystem",
    "GameInputRedistService",
];
/// Servizi mai da fermare (contains lowercase)
pub const PROTECT_SERVICE: &[&str] = &[
    "windefend",
    "mpssvc",
    "bfe",
    "wscsvc",
    "eventlog",
    "rpc",
    "rpcss",
    "dcomlaunch",
    "winmgmt",
    "schedule",
    "dnscache",
    "dhcp",
    "audiosrv",
    "profsvc",
    "samss",
    "lsm",
    "plugplay",
    "power",
    "themes",
    "usermanager",
    "coremessaging",
    "staterepository",
    "cryptsvc",
    "netprofm",
    "nsi",
    "iphlpsvc",
    "tailscale*",
    "aqua*",
    "nvcontainer*",
    "nvdisplay*",
    "wslservice",
    "trustedinstaller",
];
pub fn service_protected(name_lower: &str) -> bool {
    // nome esatto, oppure pattern con '*' (es. "aqua*"): niente piu' confronti per sottostringa
    PROTECT_SERVICE.iter().any(|p| like(name_lower, p))
}

pub fn like(text: &str, pattern: &str) -> bool {
    let t = text.to_lowercase();
    let p = pattern.to_lowercase();
    let parts: Vec<&str> = p.split('*').collect();
    let mut pos = 0usize;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() { continue; }
        if i == 0 {
            if !t.starts_with(part) { return false; }
            pos = part.len();
        } else if i == parts.len() - 1 {
            if !t.ends_with(part) { return false; }
        } else {
            match t[pos..].find(part) {
                Some(found) => pos += found + part.len(),
                None => return false,
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servizi_protetti_nomi_esatti() {
        assert!(service_protected("windefend"));
        assert!(service_protected("rpcss"));
        // il preset sensori non deve essere bloccato dalla parola "sens"
        assert!(!service_protected("sensorservice"));
        assert!(!service_protected("sensordataservice"));
        assert!(!service_protected("sensrsvc"));
        // i pattern con * continuano a proteggere le famiglie
        assert!(service_protected("aquacomputerservice"));
        assert!(service_protected("nvcontainerlocalsystem"));
        assert!(service_protected("tailscaleservice"));
        assert!(!service_protected("spooler"));
    }

    #[test]
    fn msedgewebview2_non_piu_in_kill() {
        assert!(!KILL_APPS.contains(&"msedgewebview2"));
    }
}
