# Lessons for the developer bot

One-line rules learned from repeated review findings. Read this file before you start work. See "Lessons" in `.claude/agents/developer.md` for how a rule gets here.

<!-- Format: - Rule, in one line. (Why, and the PR numbers that showed it.) -->

- Before calling a criterion covered, break the code it tests on purpose and see the test fail, because a setup can pass on its own. (QA found setups that passed without the code in PR 13, where the PostGIS image turned PostGIS on before the migration, and PR 19, where dropping duplicate_link failed the run before any write.)
