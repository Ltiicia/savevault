# Guia de Setup & Empacotamento (Linux & Windows)

## 1. Linux

### Dependências do Sistema e `rclone`

#### Fedora / RHEL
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

#### Ubuntu / Debian
```bash
sudo apt-get update && sudo apt-get install -y \
  libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  patchelf \
  rpm \
  rclone
```

#### Arch Linux
```bash
sudo pacman -S --needed \
  webkit2gtk-4.1 \
  base-devel \
  curl \
  wget \
  file \
  openssl \
  appmenu-gtk-module \
  libappindicator-gtk3 \
  librsvg \
  rclone
```

### Bandeja do Sistema no GNOME (Wayland)
Para visualizar o ícone do SaveVault na barra superior do GNOME, instale e habilite a extensão oficial **AppIndicator and KStatusNotifierItem Support**:
```bash
sudo dnf install -y gnome-shell-extension-appindicator
```

### Rust Toolchain (`rustup`)
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### Empacotamento no Linux (`.AppImage`, `.deb`, `.rpm`)
```bash
npm install
npm run tauri build -- --bundles appimage,deb,rpm
```
Os instaladores serão gerados em `src-tauri/target/release/bundle/`.

---

## 2. Windows (10 / 11)

### Pré-requisitos
1. **Microsoft Visual Studio C++ Build Tools** (carga *Desktop development with C++*) e **WebView2 Runtime** (nativo no Windows 11).
2. **Rust Toolchain** (`rustup-init.exe`) e **Node.js 20+**.
3. **`rclone` no PATH:**
   ```powershell
   winget install Rclone.Rclone
   ```

### Empacotamento no Windows (`.exe` NSIS)
```powershell
npm install
npm run tauri build -- --bundles nsis
```
O instalador será gerado em `src-tauri/target/release/bundle/nsis/`.

---

## 3. Configuração Inicial do `rclone` (Linux & Windows)
Configure qualquer remoto compatível com `rclone` (Google Drive, OneDrive, S3, Nextcloud, WebDAV, etc.). Por padrão, o SaveVault aponta para `gdrive:GameSaves`:
```bash
rclone config
rclone mkdir gdrive:GameSaves
rclone lsd gdrive:GameSaves
```

## 4. Ludusavi (Opcional)
Caso utilize perfis de jogos e queira descoberta automática de diretórios locais, instale o binário `ludusavi` no `PATH`.
