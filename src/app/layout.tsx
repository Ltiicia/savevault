import type { Metadata } from "next";
import type { ReactNode } from "react";
import "./globals.css";

export const metadata: Metadata = {
  title: "SaveVault",
  description: "Local-first desktop folder sync and automated cloud backup manager for Linux",
};

interface RootLayoutProps {
  readonly children: ReactNode;
}

export default function RootLayout({ children }: RootLayoutProps) {
  return (
    <html lang="pt-BR" className="dark [color-scheme:dark]">
      <body className="bg-vault-canvas text-vault-ink antialiased selection:bg-white/20 selection:text-white">
        <a
          href="#main-content"
          className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-md focus:bg-vault-ink focus:px-3 focus:py-1.5 focus:text-sm focus:font-medium focus:text-vault-canvas"
        >
          Ir para o conteúdo principal
        </a>
        {children}
      </body>
    </html>
  );
}
