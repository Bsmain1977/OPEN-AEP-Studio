# OPEN AEP Studio — paquet de publication GitHub

Cible : Open CAD Studio v2026.48, API 33, Windows x86-64.

## État de cette première distribution
Ce dépôt est un squelette de plugin installable destiné à valider la chaîne GitHub Releases et l'apparition du ruban OPEN AEP. Les commandes AEP_PIPE, AEP_NODE et AEP_CALCULATE affichent pour l'instant un message indiquant qu'elles sont en développement. Ce n'est pas encore le logiciel AEP complet.

## Publication
1. Créer un dépôt GitHub public nommé `OPEN-AEP-Studio`.
2. Envoyer tous les fichiers de ce dossier dans la branche `main`.
3. Autoriser GitHub Actions dans Settings > Actions > General.
4. Créer et pousser un tag :
   `git tag v0.1.0`
   `git push origin v0.1.0`
5. GitHub Actions compile la DLL Windows x64 et publie deux assets dans une GitHub Release.
6. Dans Open CAD Studio : `PLUGINS` > Add a repository > saisir `OWNER/OPEN-AEP-Studio` > choisir `v0.1.0` > Install.
7. Redémarrer Open CAD Studio : l'onglet OPEN AEP doit apparaître.

## Compatibilité
- `ocs_plugin_api` est épinglé sur Open CAD Studio `v2026.48`.
- `acadrust` est épinglé sur le commit exact référencé par le Cargo.lock de cette version hôte.
- Le workflow renseigne les métadonnées du compilateur et de la source codec dans `plugin.toml`.
- La DLL n'est pas incluse dans ce ZIP : elle est produite par GitHub Actions après publication du dépôt et du tag.

## Documentation
https://github.com/HakanSeven12/OpenCADStudio/tree/main/docs/plugin-template
https://github.com/HakanSeven12/OpenCADStudio/blob/v2026.48/docs/plugin-architecture.md
