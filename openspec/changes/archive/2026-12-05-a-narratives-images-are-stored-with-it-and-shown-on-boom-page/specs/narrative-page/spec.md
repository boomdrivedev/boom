## ADDED Requirements

### Requirement: The page shows a narrative's image

The page of a version SHALL give each image whose address is `blob:sha256-<hex>`, and whose fingerprint the version names in its images, as `<img>` with the source `<base>/images/sha256-<hex>` and the image's words as `alt`. The page SHALL give each other image as its words, `[image: <words>]`, with no address.

#### Scenario: An image on the page

- **WHEN** a version names the image `<hex>` and its body holds `![The parts](blob:sha256-<hex>)`, and its page is asked for
- **THEN** the page gives `<img src="/<token>/images/sha256-<hex>" alt="The parts">`

#### Scenario: An image that the version does not name

- **WHEN** another program commits a narrative's version whose body holds `![The parts](blob:sha256-<hex>)` and whose images are empty, and its page is asked for
- **THEN** the page gives `[image: The parts]` as text, and its HTML holds no `<img>` element

#### Scenario: An image of another host in an included claim

- **WHEN** a narrative includes a decision whose body holds `![The parts](https://example.com/parts.svg)`, and the narrative's page is asked for
- **THEN** the page gives `[image: The parts]` as text, and its HTML holds no URL of another host

### Requirement: boom serves an image under the token

`GET <base>/images/sha256-<hex>` SHALL answer the bytes of the blob `<hex>`, with the type that its bytes give: `image/svg+xml`, `image/png`, `image/jpeg` or `image/webp`. Boom SHALL answer 404 where no version of a narrative names `<hex>` in its images, or where its bytes are not an image of the four types of 1 MiB or less. The response SHALL have the header `Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; sandbox`.

#### Scenario: A PNG served

- **WHEN** a version names the PNG `<hex>`, and a request with the token asks for `images/sha256-<hex>`
- **THEN** boom answers 200 with `Content-Type: image/png` and the bytes of the image

#### Scenario: An SVG with a script

- **WHEN** a version names an SVG that holds `<script>alert(1)</script>`, and a request with the token asks for it
- **THEN** boom answers 200 with `Content-Type: image/svg+xml`, the bytes of the SVG, and the policy `default-src 'none'; style-src 'unsafe-inline'; sandbox`

#### Scenario: A blob that is no image

- **WHEN** a request with the token asks for `images/sha256-<hex>`, where `<hex>` is the fingerprint of a narrative's body
- **THEN** boom answers 404

#### Scenario: An image with no token

- **WHEN** a request asks for `/images/sha256-<hex>` with no token
- **THEN** boom answers 404

## MODIFIED Requirements

### Requirement: The page runs nothing from a body or another host

The page SHALL give each raw HTML of a body as text. Each response but an image's SHALL have the header `Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; img-src 'self'; form-action 'self'`. The page SHALL hold its own style, SHALL load nothing from another host, and SHALL hold no script but boom's page script and Mermaid's, each of which boom serves.

#### Scenario: A script in a body

- **WHEN** a narrative's body holds `<script>alert(1)</script>`
- **THEN** the page gives the characters `<script>alert(1)</script>` as text, and the one `<script>` element of the page is boom's page script, whose source is `/<token>/page.js`

#### Scenario: Nothing from another host

- **WHEN** the page of a narrative is asked for
- **THEN** its HTML holds no URL of another host, and the response has the policy header

#### Scenario: A script in a diagram

- **WHEN** a narrative's body holds a fenced `mermaid` code block with `a["<script>alert(1)</script>"] --> b`
- **THEN** the page gives the characters `<script>alert(1)</script>` as text in the block, and the HTML of the page holds two `<script>` elements, boom's page script and Mermaid's

#### Scenario: The image of a page loads

- **WHEN** the page of a version that names an image is asked for
- **THEN** the response has the policy header with `img-src 'self'`
