/** 정책 문서 하나. 언어별 파일(ko.ts, en.ts)이 이 모양으로 내용을 낸다. */
export type LegalDocId = "privacy" | "terms" | "security";

export type LegalSection = {
  heading: string;
  /** 문단. */
  paragraphs?: string[];
  /** 글머리 목록. */
  items?: string[];
};

export type LegalDocument = {
  title: string;
  /** 시행일·갱신일 같은 한 줄. */
  updated: string;
  intro: string;
  sections: LegalSection[];
};

export type LegalSet = Record<LegalDocId, LegalDocument>;

export const legalPaths: Record<LegalDocId, string> = {
  privacy: "/privacy",
  terms: "/terms",
  security: "/security",
};

/** 주소 경로가 정책 문서면 그 문서 id를 돌려준다. */
export function legalDocFromPath(path: string): LegalDocId | null {
  const clean = path.replace(/\/+$/, "") || "/";
  const found = (Object.keys(legalPaths) as LegalDocId[]).find(id => legalPaths[id] === clean);
  return found ?? null;
}
