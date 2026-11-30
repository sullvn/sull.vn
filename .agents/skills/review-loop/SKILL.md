---
name: review-loop
description: Run a convergence loop of independent code reviews on a branch, applying fixes between rounds until reviewers stop asking for changes. Use when asked to review and clean up a change in a loop, or to "review until it converges".
---

You orchestrate. You never review the code yourself. Each round, a fresh reviewer reads the change, you weigh and apply its findings, and the next fresh reviewer starts again.

## Settle First

Ask for anything the request leaves open, then don't ask again unless something below says to:

- **Target**: usually the current branch against the main branch (`git diff main...HEAD`)
- **Reviewers**: which model reviews each round. A different model for the first round gives a second perspective. Every round uses a new agent, never a resumed one.
- **Stop**: how many clean rounds in a row end the loop (default 2), and a cap on rounds (default 10). A round is clean when it brings nothing labelled must or should. A real bug found at the cap still gets fixed and reviewed.
- **Commits**: whether to commit after each round (default yes, on the target branch)

## Each Round

1. **Brief**: fill in [brief.md](brief.md) and launch the reviewer. Point it at the skills that cover the change's languages, starting with `code-quality`, rather than restating their rules.
2. **Weigh**: check each finding against the code before acting on it, including the label the reviewer gave it. For each one:
   - **Apply** it if it's right. Apply a nit only if it's quick and clearly better.
   - **Decline** it if it's wrong or makes things worse, and add the reason to the settled list.
   - **Ask the user** if it changes behavior rather than code, reverses an earlier round, or reaches outside the change. Don't apply it until they answer.
3. **Apply**: make the changes. If one makes something from an earlier round unnecessary, such as a guard or a message, remove that too. Then search for comments, docs, test names and test messages that describe what changed, and update them in the same round. Most later rounds otherwise find this drift.
4. **Verify**: run the project's checks. When behavior changed, also run the app and exercise the change.
5. **Commit**: one commit per round. Say why in the message, as later reviewers read it to learn what was settled.
6. **Carry forward**:
   - Add each decision and user answer to the settled list, with its reason.
   - Add any technique a reviewer reports that the brief doesn't already have.
   - Count the round as clean if it brought nothing labelled must or should, even if you applied nits.
7. **Report**: tell the user in a few lines what the round found, what you did, and where the count stands.

## Stop

End the loop when the stop count of clean rounds in a row is reached, or at the cap. Then report:

- how many rounds ran and how many came back clean
- what changed, grouped into larger changes, real bugs and wording
- what was declined and why
- which checks ran, and any that didn't

## Watch For

- **Churn**: fresh reviewers can always find something to polish. That's why only must and should findings keep the loop going. If reviewers start labelling polish as should, say so and offer to stop.
- **Oscillation**: if a finding undoes an earlier round's change, choose once, give the reason and settle it, so the next reviewer doesn't flip it back.
- **Drift into behavior**: a reviewer judging code quality can still propose behavior changes. Those are the user's to decide.
- **Your own fixes**: a fix can leave stale comments or dead code behind, which the next round then finds. Check before you commit.
