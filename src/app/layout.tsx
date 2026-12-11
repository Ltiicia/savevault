import type { Metadata } from "next";
import type { ReactNode } from "react";
import "./globals.css";

export const metadata: Metadata = {
  title: "SaveVault",
  description: "Native Linux game save manager and Google Drive sync utility",
};

interface RootLayoutProps {
  readonly children: ReactNode;
}

export default function RootLayout({ children }: RootLayoutProps) {
  return (
    <html lang="pt-BR" className="dark">
      <body className="bg-vault-canvas text-vault-ink antialiased selection:bg-white/20 selection:text-white">
        {children}
      </body>
    </html>
  );
}
