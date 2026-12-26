import * as S from "./source";
import { memo, useMemo } from "react";
import hljs from "highlight.js/lib/core";
import rust from "highlight.js/lib/languages/rust";
import python from "highlight.js/lib/languages/python";
import typescript from "highlight.js/lib/languages/typescript";
import json from "highlight.js/lib/languages/json";
import sql from "highlight.js/lib/languages/sql";
import type { Item } from "@/api/code";

hljs.registerLanguage("rs", rust);
hljs.registerLanguage("py", python);
hljs.registerLanguage("ts", typescript);
hljs.registerAliases(["tsx", "jsx", "js", "mjs"], { languageName: "ts" });
hljs.registerLanguage("json", json);
hljs.registerLanguage("sql", sql);

export const Source = memo(function Source({ item }: { item: Item }) {
  const { target, source, line = 1 } = item;
  const language = target.split(":")[0]?.split(".").at(-1) ?? "";
  const code = source?.replace(/\r?\n$/, "") ?? "";
  const html = useMemo(
    () => (hljs.getLanguage(language) ? hljs.highlight(code, { language }).value : undefined),
    [code, language],
  );
  if (source === undefined) return null;
  const focus = Number(/:(\d+)$/.exec(target)?.[1]) - line;
  const count = code.split("\n").length;
  return (
    <S.Code tabIndex={0} aria-label={target}>
      <b aria-hidden="true">{Array.from({ length: count }, (_, i) => i + line).join("\n")}</b>
      {focus >= 0 && focus < count && <S.Highlight line={focus} />}
      {html === undefined ? (
        <samp>{code}</samp>
      ) : (
        <samp dangerouslySetInnerHTML={{ __html: html }} />
      )}
    </S.Code>
  );
});
