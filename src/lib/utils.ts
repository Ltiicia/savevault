import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}

export function formatShortPath(rawPath: string): string {
  const normalized = rawPath.replace(/^\/home\/[^/]+/, "~");
  const segments = normalized.split("/").filter(Boolean);
  if (segments.length <= 4) {
    return normalized;
  }
  const prefix = normalized.startsWith("~") ? "~" : "";
  const tail = segments.slice(-3).join("/");
  return `${prefix}/…/${tail}`;
}

export function formatTimestamp(isoDate: string | null): string {
  if (!isoDate) {
    return "Nunca sincronizado";
  }
  const parsed = new Date(isoDate);
  if (Number.isNaN(parsed.getTime())) {
    return "Data inválida";
  }
  return new Intl.DateTimeFormat("pt-BR", {
    day: "2-digit",
    month: "2-digit",
    year: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  }).format(parsed);
}

export function extractInitials(gameName: string): string {
  const words = gameName.trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) {
    return "SV";
  }
  if (words.length === 1) {
    return words[0].slice(0, 2).toUpperCase();
  }
  return `${words[0][0]}${words[1][0]}`.toUpperCase();
}
