## MODIFIED Requirements

### Requirement: A note form takes the selected words

Each note form SHALL hold one text box, the note, with the visible label "Your note on ¶<n>", and a hidden field `selected`. Where `selected` is not empty, the `POST` SHALL write the note with those selected words, as `boom note --selected` writes it, and a refusal of the words SHALL answer 400 with Boom's words and append nothing. The box of a note that holds selected words SHALL give them marked, with the words before and after them.

#### Scenario: The note form has one box

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the page of a narrative's version is asked for
- **THEN** the form of paragraph 3 holds one `textarea`, `words`, labelled "Your note on ¶3", a hidden `selected`, and no other text field

#### Scenario: A note on selected words sent from the page

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the form of paragraph 2 sends `selected` `never changed` and the words "Say who could change it."
- **THEN** the log gets one `noted` entry of chuck for paragraph 2 that holds the selected words `never changed`, and boom answers 303 to the page at `#p2`

#### Scenario: Selected words that the paragraph does not hold, sent from the page

- **WHEN** the form of paragraph 2 sends `selected` `always changed`, which paragraph 2 does not hold
- **THEN** boom answers 400, says that paragraph 2 does not hold `always changed`, and appends nothing

#### Scenario: Selected words in a note's box

- **WHEN** chuck wrote a note on paragraph 2 with the selected words `never changed`, and the page of the version is asked for
- **THEN** the note's box gives `<mark>never changed</mark>` between the words before and after it

### Requirement: The page asks for the key's touch where the act was made

Each act of the page that the person's key signs SHALL sign on a thread of its own, one at a time, and boom SHALL answer its form once the act has ended, while it answers each other request. No page SHALL reload itself while a key waits. Each form SHALL say beside its button "Your security key will ask for a touch." While the key waits, the place of the act SHALL say "Touch your security key to sign the <act>." Another act meanwhile SHALL be answered 409, and append nothing.

#### Scenario: A key that waits for a touch

- **WHEN** the settings name chuck's key, the form of paragraph 3 sends a note, and the key waits for a touch
- **THEN** boom has not answered the form, the page asked for meanwhile says at paragraph 3 "Touch your security key to sign the note.", names the key, and holds no `http-equiv="refresh"`, and the log gets no `noted` entry

#### Scenario: A key that answers while the page asks

- **WHEN** the note's key waits for a touch, and then signs within the bound
- **THEN** boom answers the form 303 to the page at `#p3`, the log gets one `noted` entry, signed by the key once, and the page shows the note and no box

#### Scenario: Another act while the key waits

- **WHEN** a note's key waits for a touch, and the form of paragraph 2 sends a note
- **THEN** boom answers 409, and appends nothing

#### Scenario: A form says that the key will ask

- **WHEN** the settings name chuck's key, and the page of a narrative's version is asked for
- **THEN** each note form says "Your security key will ask for a touch." beside its button

### Requirement: The page lets a signature go at its bound

Once the key of an act of the page has waited its bound, 120 seconds or the seconds of `boom page --touch-for`, boom SHALL let its signature go, end each program that it started for the act, append nothing, and answer the act's form 303 to its place. The place SHALL say "The signature timed out." once, with the act's form again, its words, and Try again. A signature that the key makes after the bound SHALL append nothing. The page SHALL then take another act.

#### Scenario: A key that never answers

- **WHEN** a note's key waits past the bound
- **THEN** boom answers the form 303 to the page at `#p3`, paragraph 3 says "The signature timed out." and that no note was written, gives the note's words in a form that sends them again with Try again, holds no refresh, and the log gets no `noted` entry

#### Scenario: Another note after the timeout

- **WHEN** the signature of a note timed out, and the form of paragraph 2 sends a note whose key signs
- **THEN** the log gets that `noted` entry

#### Scenario: A touch after the bound

- **WHEN** the key of a note that timed out signs after the bound
- **THEN** the log gets no `noted` entry for it

#### Scenario: An accept whose key never answers

- **WHEN** the form of a ruling on the view "Waiting on you" sends `act=accept`, and its key waits past the bound
- **THEN** the ruling's batch first says "Touch your security key to sign the accept.", then boom answers the form 303 to the batch, which says that no accept was written, with Try again and the form's `batch`, `act` and `back`, and the log gets no entry

## ADDED Requirements

### Requirement: The wait names the key as the person knows it

While a key waits, the place of the act SHALL say "Touch your security key when it blinks", with the key's kind as `ssh-keygen` names it, such as `ECDSA-SK`, its fingerprint, `SHA256:<base64>`, and the key of Boom's settings by its path. Where the settings name a passphrase program, the place SHALL name it and say that the touch signs; where they name none, it SHALL say that a prompt of another program, such as 1Password, is not Boom's. It SHALL give the bound.

#### Scenario: The key named while it waits

- **WHEN** Boom's settings name chuck's key, a security key of the type `sk-ssh-ed25519@openssh.com`, with no passphrase program, and its note waits for a touch
- **THEN** paragraph 3 says "Touch your security key when it blinks", `ED25519-SK`, the key's fingerprint and its path, that a prompt of another program, such as 1Password, is not Boom's, and the bound

#### Scenario: The passphrase program named while the key waits

- **WHEN** Boom's settings name chuck's key with the passphrase program `~/bin/askpass`, and its note waits for a touch
- **THEN** paragraph 3 names `~/bin/askpass`, says that it may ask first, and that only the touch of the key signs the note

### Requirement: The page signs through a process that it ends

boom page SHALL sign each act with the person's `ssh-keygen` through `boom sign`, a process of boom's own in a process group of its own, which signs through weir-sign the act on its standard input and writes the signature on its standard output. At the bound, boom SHALL end that group, with each program that it started, before it answers the act's form, so the person's key is free for the next act.

#### Scenario: The key free after the timeout

- **WHEN** `boom page --touch-for 3` signs through an `ssh-keygen` that holds the security key until it is touched, and a note's key waits past the bound
- **THEN** boom ends that `ssh-keygen` and each program that it started, and the next note's key signs, and the log gets that `noted` entry

### Requirement: The page says what failed where the key's program failed

Where the key's program fails after the key began to wait, boom SHALL answer the act's form 303 to its place. The place SHALL say once, in the person's words, that the act was not written, with the program's own words under them, and the act's form again with its words and Try again. For "device not found" it SHALL say "Boom couldn't reach your security key. Check that it's plugged in, then try again."; for another failure, "Your security key did not sign the <act>."

#### Scenario: A key that is not plugged in

- **WHEN** the note's key program ends with "Couldn't sign message: device not found"
- **THEN** boom answers the form 303 to the page at `#p3`, paragraph 3 says "Boom couldn't reach your security key. Check that it's plugged in, then try again.", gives `device not found` under it, gives the note's words in a form with Try again, and the log gets no `noted` entry

#### Scenario: Another failure of the key's program

- **WHEN** the note's key program ends with "Couldn't sign message: invalid format"
- **THEN** paragraph 3 says "Your security key did not sign the note.", gives `invalid format` under it, and gives the note's words in a form with Try again

### Requirement: The page script holds the page while a key waits

On a narrative's page, when a note form or an act form is sent, the page script SHALL show at it the box that asks for the touch, and disable each other note form and act form of the page until the answer comes. It SHALL send with the form the words and selected words of each other note form that is open, as `keep`, `keep-words` and `keep-selected`, and the page that the answer sends the browser to SHALL give each such form open with them.

#### Scenario: The touch asked at the form

- **WHEN** in a browser the person sends a note on paragraph 3, and the key waits for a touch
- **THEN** paragraph 3 says "Touch your security key to sign the note.", the form of paragraph 2 is disabled, and after 3 seconds the page has not reloaded

#### Scenario: An open form survives a waiting key

- **WHEN** in a browser the person opened the form of paragraph 2 and typed words in it, and then sent a note on paragraph 3 whose key waits and then signs
- **THEN** the page shows the note after paragraph 3, and the form of paragraph 2 is open, with its words

#### Scenario: A form kept by the page of the answer

- **WHEN** the form of paragraph 3 sends a note with `keep` `p2`, `keep-words` "Name it." and `keep-selected` `never changed`, and its key signs
- **THEN** the page at `#p3` gives the form of paragraph 2 open, with "Name it." in its box and `never changed` in its `selected` and its quote, and the page asked for after it gives that form closed and empty

### Requirement: The page script takes the selected words

On a narrative's page, when the person opens the note form of a paragraph while they have words of that paragraph selected, the page script SHALL put those words in the form's `selected`, each run of white space one space, and show them above the note box as a quote with Clear, which empties both. A selection outside the paragraph SHALL put nothing there. With the script off, the form SHALL give the note box alone, and the note is on the whole paragraph.

#### Scenario: Words selected in paragraph 3

- **WHEN** in a browser the person selects words of paragraph 3 and opens its note form
- **THEN** the form's `selected` holds those words, and the form shows them as a quote with Clear above its one text box

#### Scenario: Clear

- **WHEN** the form of paragraph 3 shows selected words, and the person clicks Clear
- **THEN** the form's `selected` is empty, and no quote shows

#### Scenario: A selection outside the paragraph

- **WHEN** in a browser the person selects words of paragraph 2 and opens the note form of paragraph 3
- **THEN** the form's `selected` is empty, and no quote shows

#### Scenario: The note form with the script off

- **WHEN** a browser with its scripts off opens a narrative's page and the note form of paragraph 3
- **THEN** the form shows one text box and no quote, and a note sent from it holds no selected words
