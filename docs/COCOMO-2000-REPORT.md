# COCOMO II.2000 & COCOMO 81 Engineering Report — `Saffron Grill`

- **Repository:** https://github.com/cyberia-org/saffron-grill
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/saffron-grill/cocomo.html
- **Reference: [Google Maps listing](https://maps.app.goo.gl/EWS6Gjd4fjtWM3nc9?g_st=ac).**
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust (`crates/*`) | 4 | 222 | 17 | 4 | **201** |
| Web Frontend (`web/`) | 3 | 120 | 0 | 2 | **118** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 64 | 11 | 0 | **53** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **379** |
| **All Tracked Text Total** | **17** | — | — | — | **453** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.379$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.379 | 0.87 | 131.7 | 2.37 | 0.37 | **$9,755** | **8,29,147** |
| Basic COCOMO 81 — Semi-Detached | 0.379 | 1.01 | 153.8 | 2.51 | 0.40 | **$11,393** | **9,68,381** |
| COCOMO II.2000 — Nominal | 0.379 | 1.01 | 153.8 | 3.68 | 0.27 | **$11,387** | **9,67,890** |
| COCOMO II.2000 — Classical Calibrated | 0.379 | 0.50 | 76.7 | 2.98 | 0.17 | **$5,679** | **4,82,676** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.379 | 0.24 | 36.1 | 2.42 | 0.10 | **$2,675** | **2,27,335** |

### B. All Tracked Text ($K = 0.453$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.453 | 1.04 | 158.8 | 2.54 | 0.41 | **$11,764** | **9,99,916** |
| Basic COCOMO 81 — Semi-Detached | 0.453 | 1.24 | 187.8 | 2.69 | 0.46 | **$13,912** | **11,82,498** |
| COCOMO II.2000 — Nominal | 0.453 | 1.23 | 187.1 | 3.92 | 0.31 | **$13,854** | **11,77,627** |
| COCOMO II.2000 — Classical Calibrated | 0.453 | 0.61 | 92.1 | 3.15 | 0.19 | **$6,818** | **5,79,559** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.453 | 0.28 | 42.9 | 2.54 | 0.11 | **$3,175** | **2,69,896** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **379 SLOC** (`10` files) | **453 SLOC** (`17` files) |
| **COCOMO II.2000 — Nominal** | **1.01 PM** · 3.68 mo · **$11,387** (`9,67,890 INR`) | 1.23 PM · 3.92 mo · **$13,854** (`11,77,627 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.50 PM** · 2.98 mo · **$5,679** (`4,82,676 INR`) | 0.61 PM · 3.15 mo · **$6,818** (`5,79,559 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.24 PM** · 2.42 mo · **$2,675** (`2,27,335 INR`) | 0.28 PM · 2.54 mo · **$3,175** (`2,69,896 INR`) |
