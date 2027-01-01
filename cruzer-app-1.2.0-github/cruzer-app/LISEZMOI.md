# Cruzer (application Rust / Tauri 2)

L'application affiche https://app.cruzer-bot.com dans sa propre fenêtre et ajoute :
checkpoints dans la fenêtre principale, et sur PC : Ctrl+Maj+C, premier plan, rappel du mardi,
zone de notification, démarrage avec Windows. Fermer la fenêtre la range près de l'horloge ;
« Quitter » est dans le menu de l'icône.

## Construire avec GitHub (rien à installer sur ton PC)
1. Crée un dépôt GitHub **public** et envoie-y tout le contenu de ce dossier (y compris `.github`).
2. Onglet **Actions** → **Construire Cruzer** → **Run workflow**.
3. Les fichiers `Cruzer-setup.exe` et `Cruzer.apk` apparaissent dans **Releases**.
4. Dans `index.html` du site, mets `const APP_REPO = "pseudo/depot";` puis redéploie.

## Mise à jour automatique du programme (PC)
À faire avant de distribuer la première version.
1. `npx @tauri-apps/cli@2 signer generate -w cruzer.key` (garde ce fichier secret).
2. Dépôt → Settings → Secrets and variables → Actions :
   - Secret `TAURI_SIGNING_PRIVATE_KEY` : contenu de `cruzer.key`
   - Secret `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` : ton mot de passe
   - Variable `UPDATER_PUBKEY` : contenu de `cruzer.key.pub`
3. Pour publier une nouveauté : augmente `version` dans `src-tauri/tauri.conf.json`, puis relance le workflow.

## Android
L'APK est signé avec une clé de test propre à chaque construction : il faut désinstaller
l'ancienne version avant d'installer la nouvelle. Pour le Play Store, il faudra une vraie clé.
