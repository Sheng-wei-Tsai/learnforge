import { useEffect, useId, useState } from "react";
import mermaid from "mermaid";

/**
 * Editorial Mermaid skin derived from cathrynlavery/diagram-design:
 *  - 1px hairline borders, zero drop shadows, max 6px border-radius
 *  - Single editorial accent (Teal #2dd4bf / #115e59) for 1–2 focal nodes
 *  - Sans-serif node labels (Inter) + monospace masked edge labels (JetBrains Mono)
 *  - Strict securityLevel + generous 4px-grid node spacing
 */
mermaid.initialize({
  startOnLoad: false,
  theme: "base",
  securityLevel: "strict",
  themeVariables: {
    fontFamily: '"Inter", -apple-system, BlinkMacSystemFont, sans-serif',
    fontSize: "13px",
    background: "#0b1120",
    primaryColor: "#111a2e",
    primaryTextColor: "#e2e8f0",
    primaryBorderColor: "#2b3b55",
    secondaryColor: "#162238",
    secondaryTextColor: "#e2e8f0",
    secondaryBorderColor: "#2b3b55",
    tertiaryColor: "#162238",
    tertiaryTextColor: "#e2e8f0",
    tertiaryBorderColor: "#2b3b55",
    lineColor: "#64748b",
    textColor: "#e2e8f0",
    edgeLabelBackground: "#0b1120",
    clusterBkg: "#0f172a",
    clusterBorder: "#2b3b55",
    nodeBorder: "#2b3b55",
    mainBkg: "#111a2e",
    actorBkg: "#111a2e",
    actorBorder: "#2b3b55",
    actorTextColor: "#e2e8f0",
    actorLineColor: "#334155",
    signalColor: "#94a3b8",
    signalTextColor: "#e2e8f0",
    labelBoxBkgColor: "#111a2e",
    labelBoxBorderColor: "#2b3b55",
    labelTextColor: "#e2e8f0",
    loopTextColor: "#94a3b8",
    noteBkgColor: "#132a33",
    noteBorderColor: "#2dd4bf",
    noteTextColor: "#f0fdfa",
    activationBkgColor: "#115e59",
    activationBorderColor: "#2dd4bf",
    sequenceNumberColor: "#0b1120",
  },
  flowchart: {
    htmlLabels: true,
    curve: "linear",
    nodeSpacing: 44,
    rankSpacing: 52,
    padding: 16,
    useMaxWidth: true,
  },
  sequence: {
    actorMargin: 52,
    boxMargin: 12,
    messageMargin: 34,
    mirrorActors: false,
    useMaxWidth: true,
  },
  themeCSS: `
    .node rect, .node polygon, .node circle, .node ellipse, .node path {
      stroke-width: 1px !important;
      filter: none !important;
    }
    .node rect { rx: 6px; ry: 6px; }
    .cluster rect {
      rx: 8px; ry: 8px;
      stroke-width: 1px !important;
      stroke-dasharray: 4 3;
    }
    .edgePath .path, .flowchart-link {
      stroke-width: 1.25px !important;
    }
    .edgeLabel, .edgeLabel span, .edgeLabel p {
      font-family: "JetBrains Mono", ui-monospace, monospace !important;
      font-size: 11px !important;
      color: #94a3b8 !important;
      background-color: #0b1120 !important;
      padding: 1px 6px !important;
      border-radius: 4px;
    }
    .actor {
      stroke-width: 1px !important;
      rx: 6px; ry: 6px;
    }
    .messageText {
      font-family: "JetBrains Mono", ui-monospace, monospace !important;
      font-size: 11.5px !important;
    }
    .labelText, .nodeLabel {
      font-weight: 500;
      letter-spacing: -0.01em;
    }
  `,
});

export function MermaidDiagram({ chart }: { chart: string }) {
  const rawId = useId().replace(/:/g, "");
  const [svg, setSvg] = useState<string>("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    async function render() {
      try {
        const res = await mermaid.render(`m-${rawId}-${Math.random().toString(36).slice(2, 6)}`, chart);
        if (active) {
          setSvg(res.svg);
          setError(null);
        }
      } catch (err) {
        if (active) {
          setError(String(err));
        }
      }
    }
    if (chart.trim()) {
      void render();
    }
    return () => {
      active = false;
    };
  }, [chart, rawId]);

  if (error) {
    return <pre className="mermaid-fallback">{chart}</pre>;
  }

  return (
    <div
      className="mermaid-box"
      dangerouslySetInnerHTML={{ __html: svg }}
    />
  );
}
