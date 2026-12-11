# Setup e Empacotamento no Fedora 44 (GNOME / Wayland)

## 1. Dependências do Sistema (DNF)
```bash
sudo dnf install -y \
  webkit2gtk4.1-devel \
  openssl-devel \
  curl \
  wget \
  file \
  libappindicator-gtk3-devel \
  librsvg2-devel \
  gtk3-devel \
  patchelf \
  rclone
```

## 2. Rust Toolchain (`rustup`)
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

## 3. Configuração do `rclone` para Google Drive
Certifique-se de configurar o remoto com o nome `gdrive`:
```bash
rclone config
rclone mkdir gdrive:GameSaves
rclone lsd gdrive:GameSaves
```

## 4. Bandeja do Sistema no GNOME (Wayland)
Para visualizar o ícone do SaveVault na barra superior do GNOME, instale e ative a extensão oficial **AppIndicator and KStatusNotifierItem Support**:
```bash
sudo dnf install -y gnome-shell-extension-appindicator
```
Após instalar, faça logout/login no GNOME e habilite a extensão no aplicativo *Extensions*.

## 5. Ludusavi (Opcional)
Para descoberta automática de saves (Steam, Proton `compatdata`, Wine, Lutris, Heroic/Hydra), instale o binário `ludusavi` no `PATH` (por exemplo em `~/.local/bin/ludusavi`).

## 6. Executar em Desenvolvimento e Gerar Pacotes (`.rpm` / `AppImage`)
```bash
npm install
npm run tauri dev
npm run tauri build
```
Os artefatos empacotados serão gerados em `src-tauri/target/release/bundle/rpm/` e `src-tauri/target/release/bundle/appimage/`.
