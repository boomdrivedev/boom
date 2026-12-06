## ADDED Requirements

### Requirement: A narrative's images are part of its version's content

The content of a narrative's version SHALL hold its images, in the order of the body. A version that names no image SHALL have the content that it had before a version named images, so its fingerprint does not change.

#### Scenario: A version from before images

- **WHEN** a store holds versions of narratives that boom proposed before a version named images, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

#### Scenario: Another image

- **WHEN** an agent proposes a narrative again with the same title and a body that names another image file in the same place
- **THEN** boom gives a second version, with a different fingerprint and the other image in its images
