# Spec Delta

## ADDED Requirements

### Requirement: boom page draws a narrative's paragraphs from the judge's page

`boom page` SHALL write each paragraph of a narrative's version, and SHALL place each included claim after its paragraph or after the body, as the page that Boom's judge gives for that version, with the image address `<base>/images/sha256-`.

#### Scenario: The paragraphs of the judge's page

- **WHEN** a narrative's body holds a heading, a paragraph that names an included claim, an image that the version names and a fenced `mermaid` block, the narrative includes a claim that no paragraph names, and its page is asked for
- **THEN** each paragraph `#p<n>` of the page holds the `html` that the judge's page gives for paragraph `<n>` with the image address `/<token>/images/sha256-`, each included claim follows the paragraph after which the judge's page gives it, and the claim of `unnamed` follows the body
