import { defineConfig, globalIgnores } from "eslint/config";
import nextVitals from "eslint-config-next/core-web-vitals";
import nextTs from "eslint-config-next/typescript";

const eslintConfig = defineConfig([
  ...nextVitals,
  ...nextTs,
  {
    // Entrega 9: la CSP de producción no admite 'unsafe-inline' en estilos. Los estilos van en
    // clases (Tailwind o `globals.css`), nunca en un atributo `style`.
    files: ["**/*.tsx"],
    rules: {
      "react/forbid-dom-props": [
        "error",
        {
          forbid: [
            {
              propName: "style",
              message:
                "No uses estilos en línea: la CSP no los admite. Usa clases (Tailwind o globals.css).",
            },
          ],
        },
      ],
    },
  },
  // Override default ignores of eslint-config-next.
  globalIgnores([
    // Default ignores of eslint-config-next:
    ".next/**",
    "out/**",
    "build/**",
    "next-env.d.ts",
    "src-tauri/**",
  ]),
]);

export default eslintConfig;
