import { createElement, type ReactNode } from "react";

export type RowLane = "confirmed" | "review" | "other";

export type GenerateCopy = { generate: string; reveal: string };

export type GeneratePhase =
  | { kind: "idle" }
  | { kind: "running" }
  | { kind: "done"; files: string[]; folder?: string }
  | { kind: "error"; message: string };

export function showsGenerate(lane: RowLane): boolean {
  return lane === "confirmed" || lane === "review";
}

export function MarketJobActions({
  lane,
  copy,
  phase,
  onGenerate,
  onReveal,
}: {
  lane: RowLane;
  copy: GenerateCopy;
  phase: GeneratePhase;
  onGenerate: () => void;
  onReveal: () => void;
}) {
  if (!showsGenerate(lane)) return null;
  const nodes: ReactNode[] = [
    createElement(
      "button",
      {
        key: "generate",
        type: "button",
        className: "btn-ghost",
        disabled: phase.kind === "running",
        onClick: onGenerate,
      },
      copy.generate,
    ),
  ];
  if (phase.kind === "done") {
    if (phase.folder) {
      nodes.push(
        createElement("span", { key: "folder", className: "market-generate-folder" }, phase.folder),
      );
    }
    nodes.push(
      createElement(
        "ul",
        { key: "files", className: "market-generate-files" },
        phase.files.map((file) => createElement("li", { key: file }, file)),
      ),
    );
    nodes.push(
      createElement(
        "button",
        { key: "reveal", type: "button", className: "btn-ghost", onClick: onReveal },
        copy.reveal,
      ),
    );
  }
  if (phase.kind === "error") {
    nodes.push(createElement("p", { key: "error", className: "market-generate-error" }, phase.message));
  }
  return createElement("div", { className: "market-generate" }, nodes);
}
