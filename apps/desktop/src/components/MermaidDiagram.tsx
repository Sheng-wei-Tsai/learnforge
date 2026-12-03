import { useEffect, useId, useState } from "react";
import mermaid from "mermaid";

mermaid.initialize({
  startOnLoad: false,
  theme: "dark",
  securityLevel: "loose",
});

export function MermaidDiagram({ chart }: { chart: string }) {
  const rawId = useId().replace(/:/g, "");
  const [svg, setSvg] = useState<string>("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    async function render() {
      try {
        const res = await mermaid.render(`m-${rawId}`, chart);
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
