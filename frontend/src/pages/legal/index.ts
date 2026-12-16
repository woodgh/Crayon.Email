import { en } from "./en";
import { ko } from "./ko";
import type { LegalSet } from "./types";

export { legalDocFromPath, legalPaths } from "./types";
export type { LegalDocId, LegalDocument } from "./types";

// 정책 문서는 한국어와 영어로 둔다. 다른 언어는 영어를 보여 준다.
export function legalSet(lang: string): LegalSet {
  return lang.toLowerCase().startsWith("ko") ? ko : en;
}
