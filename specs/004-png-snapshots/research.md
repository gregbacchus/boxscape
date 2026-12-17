# Decisions
The old preview stretched arbitrary host fonts. Inter 4.0 and JetBrains Mono 2.304 are the fonts hashed in feature 002. Use those files under OFL with regular and bold weights. Rust-native rasterization avoids browser dependencies. Insta owns candidates and approval. Its binary snapshot support needs a separate diff viewer, so use dify with zero threshold. No vector intermediary. The GPL-only insta-image extension conflicts with the dependency allowlist.

Dependency checks flagged an unmaintained font parser and older SDK transport advisories. Reuse skrifa (already used by xtask metrics) and use the patched rmcp series.
