import tr from "./tr.json";
import en from "./en.json";
import type { Language } from "@/types";

const dicts = { tr, en } as const;

export function createTranslator(getLang: () => Language) {
  return (key: string): string => {
    const lang = getLang();
    const dict = dicts[lang] ?? dicts.tr;
    const parts = key.split(".");
    let cur: unknown = dict;
    for (const p of parts) {
      if (cur && typeof cur === "object" && p in cur) {
        cur = (cur as Record<string, unknown>)[p];
      } else {
        return key;
      }
    }
    return typeof cur === "string" ? cur : key;
  };
}
