import { enText } from "./en";
import { jaText } from "./ja";

export const texts = {
  ja: jaText,
  en: enText,
} as const;

export type Locale = keyof typeof texts;
export type UiText = typeof jaText;

export const defaultLocale: Locale = "ja";
