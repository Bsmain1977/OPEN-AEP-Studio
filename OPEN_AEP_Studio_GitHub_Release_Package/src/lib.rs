use ocs_plugin_api::host::{BuiltinPlugin, HostApi};
use ocs_plugin_api::manifest::{ApiVersion, PluginManifest};
use ocs_plugin_api::ribbon::{CadModule, IconKind, ModuleEvent, RibbonGroup, RibbonItem, ToolDef};

static MANIFEST: PluginManifest = PluginManifest {
    id: "org.openaep.studio",
    name: "OPEN AEP Studio",
    version: "0.1.0",
    description: "Outils de conception des réseaux AEP.",
    api_version: ApiVersion::CURRENT,
    ribbon_order: 60,
    xdata_apps: &["OPENAEP"],
    command_prefixes: &["AEP_"],
};

struct AepModule;
impl CadModule for AepModule {
    fn id(&self) -> &'static str { "open_aep" }
    fn title(&self) -> &'static str { "OPEN AEP" }
    fn ribbon_groups(&self) -> &[RibbonGroup] {
        static GROUPS: std::sync::OnceLock<Vec<RibbonGroup>> = std::sync::OnceLock::new();
        GROUPS.get_or_init(|| vec![
            RibbonGroup { title: "Projet", tools: vec![
                RibbonItem::LargeTool(ToolDef { id: "AEP_START", label: "Démarrer", icon: IconKind::Glyph("💧"), event: ModuleEvent::Command("AEP_START".into()) }),
                RibbonItem::LargeTool(ToolDef { id: "AEP_INFO", label: "À propos", icon: IconKind::Glyph("ⓘ"), event: ModuleEvent::Command("AEP_INFO".into()) }),
            ]},
            RibbonGroup { title: "Réseau", tools: vec![
                RibbonItem::LargeTool(ToolDef { id: "AEP_PIPE", label: "Conduite", icon: IconKind::Glyph("━"), event: ModuleEvent::Command("AEP_PIPE".into()) }),
                RibbonItem::LargeTool(ToolDef { id: "AEP_NODE", label: "Nœud", icon: IconKind::Glyph("●"), event: ModuleEvent::Command("AEP_NODE".into()) }),
            ]},
            RibbonGroup { title: "Hydraulique", tools: vec![
                RibbonItem::LargeTool(ToolDef { id: "AEP_CALCULATE", label: "Calcul", icon: IconKind::Glyph("∑"), event: ModuleEvent::Command("AEP_CALCULATE".into()) }),
            ]},
        ])
    }
}

struct AepPlugin;
impl BuiltinPlugin for AepPlugin {
    fn manifest(&self) -> &'static PluginManifest { &MANIFEST }
    fn ribbon(&self) -> Box<dyn CadModule> { Box::new(AepModule) }
    fn dispatch(&self, host: &mut dyn HostApi, cmd: &str) -> bool {
        let msg = match cmd {
            "AEP_START" => "OPEN AEP Studio chargé. Version initiale : ruban et commandes de diagnostic.",
            "AEP_INFO" => "OPEN AEP Studio 0.1.0 — Open CAD Studio 2026.48 / API 33.",
            "AEP_PIPE" => "AEP_PIPE : outil de tracé interactif en cours de développement.",
            "AEP_NODE" => "AEP_NODE : gestion des nœuds en cours de développement.",
            "AEP_CALCULATE" => "AEP_CALCULATE : moteur hydraulique en cours d'intégration.",
            _ => return false,
        };
        host.push_info(msg);
        true
    }
}
ocs_plugin_api::export_plugin!(AepPlugin);
