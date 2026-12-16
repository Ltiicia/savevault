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

## 3. Configuração do `rclone`
Configure qualquer remoto compatível com `rclone` (Google Drive, OneDrive, S3, Nextcloud, WebDAV, etc.). Por padrão, o SaveVault utiliza `gdrive:GameSaves`, podendo ser ajustado conforme seu remoto configurado:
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
Caso utilize perfis de jogos e queira importação automática de diretórios locais, instale o binário `ludusavi` no `PATH` (por exemplo em `~/.local/bin/ludusavi`).

## 6. Executar em Desenvolvimento e Gerar Pacote `.rpm`
```bash
npm install
npm run tauri dev
npm run tauri build -- --bundles rpm
```
Para instalar o pacote `.rpm` gerado no Fedora 44:
```bash
sudo dnf install ./src-tauri/target/release/bundle/rpm/SaveVault-0.1.0-1.x86_64.rpm
```
