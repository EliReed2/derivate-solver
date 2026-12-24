# Triage

Stage 7. One row per request after the person has used the build: a bug, a change, or a new idea, in the person's own words. Rows are numbered T1, T2 and so on, and each commit that answers one names it ("Fix the timer reset (T4)"). `C4 Verify against hand-computed cases`.

Compare at least one result with a case worked out by hand. **Severity** is *blocks use*, *wrong*, or *wanted*. **Cost** is the agent's estimate. **Disposition** is *done*, *open*, *declined* (with the reason), or *try* (built on a branch and published as a TRY commit that says how to undo it).

| # | Request, in the person's words | Expected | What happened | Severity | Cost | Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | "looks great! Can you please remove the words used section, and please add supplementals at the bottom explaing the chain rule and any other rules that are used in calcualting derivates" | No word list; the rules explained at the foot of the page | The page ended with "Words used here" and had no explanation of the rules outside a solution | wanted | small | done: `notes` in `data/strings.json`, `crates/core/src/notes.rs` |
| T2 | "great! But make the UI more sleek for the supplementals. Hide the descriptions in a box with the name that can be expanded" | A box for each rule showing its name; pressing it opens the rest | Every rule was open, which made a long page | wanted | small | done: `note` in `web/app.js`, `web/style.css` |
| T3 | "can you publish this locally on a repo named derivate-solver and make a github pages link for it" | The project is committed and the page is public on EliReed2's GitHub Pages | Nothing was committed or published (DE-7) | wanted | small | done: https://elireed2.github.io/derivate-solver/ |
