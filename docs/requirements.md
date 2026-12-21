# From an idea to requirements

Start with a decision someone needs to make. You can describe it to your assistant in everyday language. If you already know the expected outcome and the exceptions, skip to [handoff](#handoff).

You can work through the examples in a conversation or a document. To save the results in a Givn project, work with someone who has a [coding agent set up](getting-started.md). A regular ChatGPT or Claude chat doesn't automatically update the project files.

## Explore the idea

> Use `givn-ideation` to explore our CSV importer. Accounts staff need to spot missing amounts before posting payments. Ask me one question at a time. Don’t build anything yet.

Describe who does the work, what prompts them to act and how they know they’re done. Walk through what happened in order (often called **event storming**): a clerk submitted a file, the importer checked the rows, the clerk received a report. Where might the story change? If one row fails, should the clerk correct just that row or resubmit the entire file?

The assistant saves the discussion, decisions and open questions under `givn/ideation/<topic>/`. Ask it to resume by topic rather than starting over.

## Model the work with examples

Agree on the words as you go. A **file** contains **payment rows**. Each row has an **amount** field. An empty field means the amount is missing; zero is an amount. A [glossary](glossary.md) records meanings, while a [domain model](domain-model.md) shows how the things fit together.

Give the assistant a small sample and say what you expect to see:

```csv
payment,amount
A,
B,0
C,12.50
```

| Payment | Expected result |
| --- | --- |
| A | Reject the row and report “Amount is required” for A. |
| B | Accept the row. Zero is valid. |
| C | Accept the row. The amount is present. |

Ask for a [use case](use-case-model.md): the clerk’s goal, the normal sequence and what happens when something goes wrong. Read it back against the sample. If the story says “reject the file,” it disagrees with the table. Settle that decision before handing it over.

## Handoff

Ideation produces use cases and **change seeds**: short briefs for possible changes. It doesn’t start implementation. Pick one seed, check what it leaves out and name who can answer any remaining questions. You can share it with the team or ask the assistant to begin the [formal workflow](workflow.md):

> Use `givn-propose` for the CSV amount validation seed. Include the three examples above. Leave payment posting unchanged. Show me the proposal and expected results before implementation.

## Apply your own rules

**Product rules** belong in the use case and examples. For “empty fails, zero passes,” ask the team to turn both examples into automated tests and show you the results.

**Writing guidance** can apply to every proposal in your project. Ask the assistant to add this entry to `givn/config.yaml`, keeping any existing extensions:

```yaml
extensions:
  proposal:
    - "For CSV imports, show one accepted row and one rejected row, with the reason for each."
```

Ask it to show `givn instructions proposal`. Look for your sentence under **Project extension** after the built-in guidance. Edit or remove the sentence to change what appears next time. Unknown instruction names and malformed entries produce warnings and are skipped.

Seeing the sentence confirms the assistant receives the guidance. **It does not create a check** that blocks incomplete proposals or tests the importer. Review proposals for the examples yourself, or ask the team to add a separate automated check. See the [configuration reference](reference.md) and [instruction extension use case](../givn/specs/extend-an-instruction/usecase.md).