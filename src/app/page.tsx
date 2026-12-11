"use client";

export default function SaveVaultPage() {
  return (
    <main className="flex min-h-screen flex-col items-center justify-center bg-vault-canvas px-6 py-12 text-vault-ink">
      <section className="w-full max-w-lg rounded-xl border border-vault-border bg-vault-card p-8 text-center">
        <h1 className="text-xl font-semibold tracking-tight text-vault-ink">
          SaveVault
        </h1>
        <p className="mt-2 text-sm text-vault-muted">
          Next.js App Router static export shell ready for Tauri IPC integration.
        </p>
      </section>
    </main>
  );
}
