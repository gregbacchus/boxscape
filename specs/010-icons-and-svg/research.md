# Research: icon set licenses (read 2026-12-30)

| Set | What its own page says | Bundle? |
|---|---|---|
| [AWS](https://aws.amazon.com/architecture/icons/) | "We allow customers and partners to use these toolkits and assets to create architecture diagrams." No redistribution terms on the page. | Not clearly allowed |
| [Azure](https://learn.microsoft.com/en-us/azure/architecture/icons/) | "You can copy, distribute, and display the icons only for the permitted use unless granted explicit permission by Microsoft." Permitted use: architecture diagrams, training, documentation. No cropping or distorting. | No |
| [Entra](https://learn.microsoft.com/en-us/entra/architecture/architecture-icons) | Same terms as Azure; also not for marketing. | No |
| [Google Cloud](https://cloud.google.com/icons) | No terms on the part of the page read; site terms not read. | Unknown |
| [Lucide](https://github.com/lucide-icons/lucide/blob/main/LICENSE) | ISC, parts MIT. | Yes, with notices |
| [Simple Icons](https://github.com/simple-icons/simple-icons/blob/develop/DISCLAIMER.md) | CC0 project; individual icons may differ; brand guidelines apply. | Yes, filtered by each icon's license data |
| [Lobe Icons](https://github.com/lobehub/lobe-icons) (AI providers) | MIT (from search, license file not read directly). | Yes, verify first |

This is a reading of the published terms, not legal advice.

## Aggregated libraries (surveyed 2026-12-30, READMEs and license files)

| Library | Coverage | Notes |
|---|---|---|
| [theSVG](https://github.com/glincker/thesvg) | 8,100+ SVGs: AWS 739, Azure 626, Google Cloud 214, Kubernetes 38, brands 4,800+; JSON registry | MIT code; artwork stays with owners (AWS stated CC BY-ND 2.0; none stated for Azure or Google). Cloud sets labeled 2026-Q1 |
| [tech-icons](https://github.com/zhiweio/tech-icons) | 21 vendors including Entra; JSON keyword index | MIT code; artwork per vendor terms. New (2026-06), counts inconsistent |
| [diagrams](https://github.com/mingrammer/diagrams) | AWS, Azure, GCP, Kubernetes and more | MIT, long-standing redistribution precedent; PNG; no artwork license stated |
| [aws-icons-for-plantuml](https://github.com/awslabs/aws-icons-for-plantuml) | AWS architecture icons | Published by AWS Labs; icons CC BY-ND 2.0: redistribution allowed unmodified with attribution |
| [Iconify sets](https://github.com/iconify/icon-sets) | Google Cloud 221 (Apache 2.0 as listed), Kubernetes, Devicon, logos, Simple Icons | No AWS, Azure or Entra |
| [Lobe Icons](https://github.com/lobehub/lobe-icons) | 300+ AI provider and model logos, SVG | MIT package; no artwork statement in the part read |

No library of generic agentic components (agent, tool, memory, guardrail) was found.

## Source chosen: theSVG (`@thesvg/icons` 4.1.11, inspected 2026-12-30)

- 7,910 icons as SVG strings with per-icon `license`, title, categories and aliases: AWS 744, Azure 656, Google Cloud 221; 20 MB packed.
- Entra icons are included under `azure-entra-*` (about 20), plus `azure-azure-ad-b2c`. No icon named for Entra ID itself was found.
- License labels: AWS `CC-BY-ND-2.0`, Google Cloud `Apache-2.0` (not confirmed at Google), Azure `MIT`.
- The Azure `MIT` label contradicts [Microsoft's terms](https://learn.microsoft.com/en-us/azure/architecture/icons/). Do not rely on it.
- Other icons include copyleft, fair-use, proprietary and unknown labels, so bundling needs an allowlist (CC0, MIT, Apache-2.0, BSD, Unlicense).
