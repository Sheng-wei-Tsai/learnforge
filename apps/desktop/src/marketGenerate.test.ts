import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MarketJobActions, showsGenerate, type RowLane } from "./marketGenerate.ts";

const en = { generate: "Generate resume + cover letter", reveal: "Reveal in Finder" };
const zh = { generate: "產生履歷與求職信", reveal: "在 Finder 中顯示" };

function html(lane: RowLane, copy: { generate: string; reveal: string }) {
  return renderToStaticMarkup(
    createElement(MarketJobActions, {
      lane,
      copy,
      phase: { kind: "idle" },
      onGenerate: () => {},
      onReveal: () => {},
    }),
  );
}

test("generate button is only on confirmed and review rows", () => {
  assert.equal(showsGenerate("confirmed"), true);
  assert.equal(showsGenerate("review"), true);
  assert.equal(showsGenerate("other"), false);
  assert.match(html("confirmed", en), /Generate resume \+ cover letter/);
  assert.match(html("review", en), /Generate resume \+ cover letter/);
  assert.equal(html("other", en), "");
  assert.equal(html("other", zh), "");
});

test("labels are bilingual", () => {
  const i18n = readFileSync(new URL("./i18n.ts", import.meta.url), "utf8");
  assert.match(i18n, /Generate resume \+ cover letter/);
  assert.match(i18n, /Reveal in Finder/);
  assert.match(i18n, /產生履歷與求職信/);
  assert.match(i18n, /在 Finder 中顯示/);
  assert.match(html("confirmed", zh), /產生履歷與求職信/);
  const done = renderToStaticMarkup(
    createElement(MarketJobActions, {
      lane: "review",
      copy: zh,
      phase: {
        kind: "done",
        folder: "Acme Corp - Junior Go (20261217-112000)",
        files: ["resume.md", "resume.docx", "resume.pdf", "cover-letter.pdf"],
      },
      onGenerate: () => {},
      onReveal: () => {},
    }),
  );
  assert.match(done, /在 Finder 中顯示/);
  assert.match(done, /resume\.md/);
  assert.match(done, /resume\.docx/);
  assert.match(done, /resume\.pdf/);
  assert.match(done, /cover-letter\.pdf/);
  assert.match(done, /Acme Corp - Junior Go \(20261217-112000\)/);
  const running = renderToStaticMarkup(
    createElement(MarketJobActions, {
      lane: "confirmed",
      copy: en,
      phase: { kind: "running" },
      onGenerate: () => {},
      onReveal: () => {},
    }),
  );
  assert.match(running, /disabled/);
});
