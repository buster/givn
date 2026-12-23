# From an idea to requirements

Start with a decision someone needs to make. You can describe it to your assistant in everyday language. If you already know the expected outcome and exceptions, skip to [handoff](#handoff).

You can work through the examples in a conversation or a document. To save the results in a Givn project, work with someone who has a [coding agent set up](getting-started.md). A regular ChatGPT or Claude chat doesn't automatically update the project files.

## Explore the idea

> Use `givn-ideation` to explore [the process or decision]. Ask me one question at a time. Don't build anything yet.

In a project with the `knowledge` addon enabled, use the Kokomo discovery skills (`process-modelling`, `ubiquitous-language`, `context-mapping`, `feature-map`, `feature-story`) instead; `givn-ideation` is not offered in that mode.

Describe who does the work, what prompts them to act, what outcome they need and what exceptions change the process. Walk through what happened in order (often called **event storming**). Ask where the story can branch and which branch matters most.

The assistant saves the discussion, decisions and open questions under `givn/ideation/<topic>/`. Ask it to resume by topic rather than starting over.

## Model the work

Agree on the words as you go. Record definitions in a [glossary](glossary.md) and relationships in a [domain model](domain-model.md). Challenge vague or overloaded terms before they spread into the use case and tests.

Give the assistant concrete examples of inputs and expected outcomes, including boundary cases and exceptions. Ask for a [use case](use-case-model.md): the actor's goal, the normal sequence, what the system guarantees and what happens when something goes wrong. Read the written use case back against the examples. If they disagree, settle the decision before handing it over.

## Handoff

Ideation produces use cases and **change seeds**: short briefs for possible changes. It doesn't start implementation. Pick one seed, check what it leaves out and name who can answer any remaining questions. You can share it with the team or ask the assistant to begin the [formal workflow](workflow.md):

> Use `givn-propose` for [the selected seed]. Include the agreed use case and examples. Leave [out of scope] unchanged. Show me the proposal and expected results before implementation.

## Apply your own rules

**Product rules** belong in the use case and examples. Ask the team to turn the agreed examples into automated tests and show you the results.

**Writing guidance** can apply to every proposal in your project. Ask the assistant to add this entry to `givn/config.yaml`, keeping any existing extensions:

```yaml
extensions:
  proposal:
    - "For every proposal, state the primary actor, desired outcome and main exception."
```

Ask it to show `givn instructions proposal`. Look for your sentence under **Project extension** after the built-in guidance. Edit or remove the sentence to change what appears next time. Unknown instruction names and malformed entries produce warnings and are skipped.

Seeing the sentence confirms the assistant receives the guidance. **It does not create a check** that blocks incomplete proposals. Review proposals yourself for the examples, or ask the team to add a separate automated check. See the [configuration reference](reference.md) and [instruction extension use case](../givn/specs/extend-an-instruction/usecase.md).
