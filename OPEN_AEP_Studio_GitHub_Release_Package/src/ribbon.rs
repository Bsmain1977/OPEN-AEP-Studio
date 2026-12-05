
use ocs_plugin_api::host::HostApi;

pub fn dispatch(host: &mut dyn HostApi, cmd: &str) -> bool {
    let message = match cmd {
        "AEP_NEW_PROJECT" =>
            "Nouveau projet AEP",

        "AEP_PROJECT_INFO" =>
            "OPEN AEP Studio 0.3.0",

        "AEP_PIPE" =>
            "Tracer une conduite AEP",

        "AEP_NODE" =>
            "Insérer un nœud hydraulique",

        "AEP_EQUIPMENT" =>
            "Gestion des équipements",

        "AEP_CALCULATE" =>
            "Calcul hydraulique",

        "AEP_CHECK" =>
            "Vérification du réseau",

        "AEP_VIEW_2D" =>
            "Visualisation 2D",

        "AEP_VIEW_3D" =>
            "Visualisation 3D",

        "AEP_EXPLORER" =>
            "Explorateur du réseau AEP",

        "AEP_PROPERTIES" =>
            "Propriétés des conduites",

        "AEP_REPORT" =>
            "Rapport hydraulique",

        _ => return false,
    };

    host.push_info(message);
    true
}
