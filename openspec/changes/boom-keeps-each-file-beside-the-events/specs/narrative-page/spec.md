## MODIFIED Requirements

### Requirement: boom serves an image under the token

`GET <base>/images/sha256-<hex>` SHALL answer the bytes of the image `<hex>`, with the type that its bytes give: `image/svg+xml`, `image/png`, `image/jpeg` or `image/webp`. Boom SHALL answer 404 where no version of a narrative names `<hex>` in its images, or where its bytes are not an image of the four types of 1 MiB or less. The response SHALL have the header `Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; sandbox`.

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

## ADDED Requirements

### Requirement: boom serves an image that the machine keeps

Boom SHALL serve the bytes of an image from the files that the machine keeps beside the store, or from the blobs of an older boom's event. Boom SHALL answer 404 for an image that a version names and that the machine does not keep.

#### Scenario: An image that the machine does not keep

- **WHEN** another program commits a narrative's version that names the image `<hex>`, whose event lists it in `files`, and `files.sqlite` does not keep it, and a request with the token asks for `images/sha256-<hex>`
- **THEN** boom answers 404
