
use ocs_plugin_api::ribbon::{
    CadModule, IconKind, ModuleEvent, RibbonGroup, RibbonItem, ToolDef
};
use std::sync::OnceLock;

pub struct AepRibbon;

fn tool(id: &'static str, label: &'static str, glyph: &'static str) -> RibbonItem {
    RibbonItem::LargeTool(ToolDef {
        id,
        label,
        icon: IconKind::Glyph(glyph),
        event: ModuleEvent::Command(id.to_string()),
    })
}

impl CadModule for AepRibbon {
    fn id(&self) -> &'static str {
        "open_aep"
    }

    fn title(&self) -> &'static str {
        "OPEN AEP"
    }

    fn ribbon_groups(&self) -> &[RibbonGroup] {
        static GROUPS: OnceLock<Vec<RibbonGroup>> = OnceLock::new();

        GROUPS.get_or_init(|| vec![
            RibbonGroup {
                title: "Projet",
                tools: vec![
                    tool("AEP_NEW_PROJECT", "Nouveau projet", "＋"),
                    tool("AEP_PROJECT_INFO", "Informations", "ⓘ"),
                ],
            },
            RibbonGroup {
                title: "Réseau",
                tools: vec![
                    tool("AEP_PIPE", "Tracer conduite", "━"),
                    tool("AEP_NODE", "Insérer nœud", "●"),
                    tool("AEP_EQUIPMENT", "Équipements", "◇"),
                ],
            },
            RibbonGroup {
                title: "Hydraulique",
                tools: vec![
                    tool("AEP_CALCULATE", "Calcul hydraulique", "∑"),
                    tool("AEP_CHECK", "Vérifier réseau", "✓"),
                ],
            },
            RibbonGroup {
                title: "Visualisation",
                tools: vec![
                    tool("AEP_VIEW_2D", "Vue 2D", "2D"),
                    tool("AEP_VIEW_3D", "Vue 3D", "3D"),
                ],
            },
            RibbonGroup {
                title: "Données",
                tools: vec![
                    tool("AEP_EXPLORER", "Explorateur AEP", "☷"),
                    tool("AEP_PROPERTIES", "Propriétés", "⚙"),
                    tool("AEP_REPORT", "Rapport", "▤"),
                ],
            },
        ])
    }
}
