# Instruction: steps-python

`behave` mechanics. The universal rules stay in `givn instructions steps`.

- Step definition file: `features/steps/<capability>_steps.py`, one per capability.
- Binding form: `@given(`, `@when(`, `@then(`, or `@step(`.
- Unimplemented body: `raise NotImplementedError("TODO")`.
- Strict mode: every new step body starts with `raise`; a bare `pass` reports as passed.
- Single scenario: `behave -n "<title>"`.
- Use literal step phrases in decorator bindings so reuse, duplicate-binding
  detection, and archive matching remain deterministic.
- Load the shared step module for every capability; do not copy common bindings
  into each capability step file.
