## MODIFIED Requirements

### Requirement: A note written on the page

The statement and each paragraph SHALL have a form that sends a note on it. A `POST` of the form SHALL append the entry that `boom note` appends for the page's person, with no key, and Boom SHALL then send the browser to `#p<n>`. That person SHALL be the holder of the key of Boom's settings, else the one person registered. `boom page` SHALL refuse `--person`. Where the page knows no person, it SHALL give no form and say why. Boom SHALL refuse a `POST` whose `Origin` is not the page's own.

#### Scenario: A note sent

- **WHEN** the store registers ada only, Boom's settings name ada's key, and the form of paragraph 3 sends the words "Say what a drive is."
- **THEN** the log gets one `noted` entry of ada for paragraph 3 with no signature, ada's key signs nothing, and boom answers 303 to the page at `#p3`

#### Scenario: A note sent on the statement

- **WHEN** the store registers ada only, Boom's settings name ada's key, and the form of the narrative's title sends the words "Say which drive."
- **THEN** the log gets one `noted` entry of ada for paragraph 0, and boom answers 303 to the page at `#p0`

#### Scenario: A form from another site

- **WHEN** a `POST` with the token gives the header `Origin: https://example.com`
- **THEN** boom answers 403, and appends nothing

#### Scenario: Two persons

- **WHEN** the store registers ada and bo, Boom's settings name bo's key, and `boom page <name>` runs
- **THEN** the page gives its forms, and a note that one sends is bo's

#### Scenario: Two persons and no key

- **WHEN** the store registers ada and bo, Boom's settings name no key, and `boom page <name>` runs
- **THEN** the page gives no form, and says that boom does not know who writes here until Boom's settings name the person's key

#### Scenario: A person named

- **WHEN** `boom page <name> --person ada` runs
- **THEN** boom exits 2, says in one line that the key of Boom's settings says who writes on the page, and serves nothing

#### Scenario: No key in the settings

- **WHEN** the store registers ada only, Boom's settings name no key, and the form of paragraph 3 of a narrative's page sends a note
- **THEN** the page gives its forms, and the log gets one `noted` entry of ada with no signature, which counts

### Requirement: A note written on a claim's page

The page of a version of a claim, `<base>/claims/<name>@<version>`, SHALL give its statement and each paragraph of its body with the anchor `#p<n>`, each with the notes of the version on it and the note form that a narrative's page gives. A `POST` of the form SHALL write the note as a narrative's page writes it, and Boom SHALL then send the browser to the claim's page at `#p<n>`.

#### Scenario: A note sent on an invariant's statement

- **WHEN** the store registers ada only, Boom's settings name ada's key, and the form of the statement on the page of `status-read-from-events@<version>` sends the words "Say which record."
- **THEN** the log gets one `noted` entry of ada for paragraph 0 of that version, and boom answers 303 to `<base>/claims/status-read-from-events@<version>#p0`

#### Scenario: A note sent on a decision's paragraph

- **WHEN** the form of paragraph 2 on the page of a decision's version sends the words "Name it."
- **THEN** the log gets one `noted` entry for paragraph 2 that holds no selected words, and boom answers 303 to the claim's page at `#p2`, which gives the note after paragraph 2

#### Scenario: A claim's page with no key

- **WHEN** the store registers ada only, Boom's settings name no key, and the page of an invariant's version is asked for
- **THEN** the page gives the form of its statement, and a note that it sends is ada's

#### Scenario: A claim's page that knows no person

- **WHEN** the store registers ada and bo, Boom's settings name no key, and the page of an invariant's version is asked for
- **THEN** the page gives no form, and says that boom does not know who writes here until Boom's settings name the person's key

#### Scenario: A note on a version that no round waits on

- **WHEN** the form of the statement on the page of a superseded, a rejected or a withdrawn version sends a note
- **THEN** the log gets one `noted` entry for that version, which counts

### Requirement: The bar counts the person's notes not yet sent

Where the page knows its person and that person has notes not yet sent, the bar of each page that boom page serves SHALL give their count and a form that sends `POST` to `<base>/send`, with the button Send and a field `back`, the page's path under the base. The form needs no key of Boom's settings. Where the person has no note not yet sent, or the page knows no person, the bar SHALL give no count and no form.

#### Scenario: The book with two notes not yet sent

- **WHEN** the store registers ada only, ada wrote notes on two accepted versions, and the book, `<base>/`, is asked for
- **THEN** the bar gives "2 notes not yet sent" and a form with Send whose `back` is `/`

#### Scenario: A claim's page with a note not yet sent

- **WHEN** ada wrote one note on an accepted version, and the page of `status-read-from-events@<v1>` is asked for
- **THEN** the bar gives "1 note not yet sent" and Send

#### Scenario: No note to send

- **WHEN** ada's notes are all sent or on versions that wait, and the book is asked for
- **THEN** the bar gives no count of notes and no Send

#### Scenario: No key in the settings

- **WHEN** the store registers ada only, Boom's settings name no key, ada wrote a note on an accepted version with `boom note`, and the book is asked for
- **THEN** the bar gives "1 note not yet sent" and Send

#### Scenario: Two persons and no key

- **WHEN** the store registers ada and bo, each wrote a note on an accepted version, Boom's settings name no key, and `boom page` runs
- **THEN** the bar gives no count of notes and no Send

### Requirement: The page asks for the key's touch where the act was made

Each act of the page that the person's key signs SHALL sign on a thread of its own, one at a time, and boom SHALL answer its form once the act has ended, while it answers each other request. No page SHALL reload itself while a key waits. Each form of such an act SHALL say beside its buttons "Your security key will ask for a touch." While the key waits, the act's place SHALL say "Touch your security key to sign the <act>." Another such act meanwhile SHALL be answered 409, and append nothing.

#### Scenario: A key that waits for a touch

- **WHEN** the settings name ada's key, the form of a ruling on "Waiting on you" sends `act=accept`, and the key waits for a touch
- **THEN** boom has not answered the form, the view asked for meanwhile says at the ruling "Touch your security key to sign the accept.", names the key, and holds no `http-equiv="refresh"`, and the log gets no `accepted` entry

#### Scenario: A key that answers while the page asks

- **WHEN** the accept's key waits for a touch, and then signs within the bound
- **THEN** boom answers the form 303 to the view at the ruling, the log gets one `accepted` entry, signed by the key once, and the view shows no box

#### Scenario: Another act while the key waits

- **WHEN** an accept's key waits for a touch, and the form of another batch sends `act=drop`
- **THEN** boom answers 409, and appends nothing

#### Scenario: A form says that the key will ask

- **WHEN** the settings name ada's key, and the page of a narrative's version that heads a waiting batch is asked for
- **THEN** the form of its acts says "Your security key will ask for a touch." beside its buttons, and no note form says it

#### Scenario: A form sent with the script off

- **WHEN** a browser with its scripts off sends Accept from the form of a ruling on "Waiting on you", and the key signs after a touch
- **THEN** the form says "Your security key will ask for a touch." beside its buttons, the browser waits on the `POST`, and then shows the view with the ruling no more

### Requirement: The page lets a signature go at its bound

Once the key of an act of the page has waited its bound, 120 seconds or the seconds of `boom page --touch-for`, boom SHALL let its signature go, end each program that it started for the act, append nothing, and answer the act's form 303 to its place. The place SHALL say "The signature timed out." once, with the act's form again, its words, and Try again. A signature that the key makes after the bound SHALL append nothing. The page SHALL then take another act.

#### Scenario: A key that never answers

- **WHEN** the key of a narrative batch's send back, sent with a reason from the narrative's page, waits past the bound
- **THEN** boom answers the form 303 to its place, which says "The signature timed out." and that no send back was written, gives the reason in a form that sends it again with Try again, holds no refresh, and the log gets no `rejected` entry

#### Scenario: Another note after the timeout

- **WHEN** the signature of an accept timed out, the form of a claim's paragraph sends a note, and the form of another ruling sends `act=accept` whose key signs
- **THEN** the log gets that `noted` entry and that `accepted` entry

#### Scenario: A touch after the bound

- **WHEN** the key of an accept that timed out signs after the bound
- **THEN** the log gets no `accepted` entry for it

#### Scenario: An accept whose key never answers

- **WHEN** the form of a ruling on the view "Waiting on you" sends `act=accept`, and its key waits past the bound
- **THEN** the ruling's batch first says "Touch your security key to sign the accept.", then boom answers the form 303 to the batch, which says that no accept was written, with Try again and the form's `batch`, `act` and `back`, and the log gets no entry

### Requirement: The wait names the key as the person knows it

While a key waits, the place of the act SHALL say "Touch your security key when it blinks", with the key's kind as `ssh-keygen` names it, such as `ECDSA-SK`, its fingerprint, `SHA256:<base64>`, and the key of Boom's settings by its path. Where the settings name a passphrase program, the place SHALL name it and say that the touch signs; where they name none, it SHALL say that a prompt of another program, such as 1Password, is not Boom's. It SHALL give the bound.

#### Scenario: The key named while it waits

- **WHEN** Boom's settings name ada's key, a security key of the type `sk-ssh-ed25519@openssh.com`, with no passphrase program, and its accept of a ruling waits for a touch
- **THEN** the ruling's batch says "Touch your security key when it blinks", `ED25519-SK`, the key's fingerprint and its path, that a prompt of another program, such as 1Password, is not Boom's, and the bound

#### Scenario: The passphrase program named while the key waits

- **WHEN** Boom's settings name ada's key with the passphrase program `~/bin/askpass`, and its accept of a ruling waits for a touch
- **THEN** the ruling's batch names `~/bin/askpass`, says that it may ask first, and that only the touch of the key signs the accept

### Requirement: The page signs through a process that it ends

boom page SHALL sign each act with the person's `ssh-keygen` through `boom sign`, a process of boom's own in a process group of its own, which signs through weir-sign the act on its standard input and writes the signature on its standard output. At the bound, boom SHALL end that group, with each program that it started, before it answers the act's form, so the person's key is free for the next act.

#### Scenario: The key free after the timeout

- **WHEN** `boom page --touch-for 3` signs through an `ssh-keygen` that holds the security key until it is touched, and an accept's key waits past the bound
- **THEN** boom ends that `ssh-keygen` and each program that it started, and the next accept's key signs, and the log gets that `accepted` entry

#### Scenario: Nothing left after a timeout on a claim's page

- **WHEN** `boom page --touch-for 4` signs through an `ssh-keygen` that starts a program of its own and waits for a touch, the key of a claim's accept waits past the bound, and a note is then sent on the claim's page
- **THEN** the claim's batch says "The signature timed out." with Try again, neither that `ssh-keygen` nor the program that it started is left, the claim's page shows the note, and Try again with a touch writes the accept

### Requirement: The page says what failed where the key's program failed

Where the key's program fails after the key began to wait, boom SHALL answer the act's form 303 to its place. The place SHALL say once, in the person's words, that the act was not written, with the program's own words under them, and the act's form again with its words and Try again. For "device not found" it SHALL say "Boom couldn't reach your security key. Check that it's plugged in, then try again."; for another failure, "Your security key did not sign the <act>."

#### Scenario: A key that is not plugged in

- **WHEN** the key program of a ruling's drop, sent with a reason, ends with "Couldn't sign message: device not found"
- **THEN** boom answers the form 303 to the ruling's batch, which says "Boom couldn't reach your security key. Check that it's plugged in, then try again.", gives `device not found` under it, gives the reason in a form with Try again, and the log gets no `rejected` entry

#### Scenario: Another failure of the key's program

- **WHEN** the key program of an accept ends with "Couldn't sign message: invalid format"
- **THEN** the batch says "Your security key did not sign the accept.", gives `invalid format` under it, and gives a form with Try again

### Requirement: The page script holds the page while a key waits

On each page that loads the page script, when an act form is sent, the script SHALL show at it the box that asks for the touch, and disable each note form and each other act form until the answer comes. When a note form is sent, it SHALL show no box. With each it SHALL send, as `keep` and `keep-words`, the words of each other open note form and the reason of each other batch's form that holds one. The page of the answer SHALL give each such form again with them, one time.

#### Scenario: The touch asked at the form

- **WHEN** in a browser the person sends Drop from the form of a narrative's page whose note form of paragraph 2 is open, and the key waits for a touch
- **THEN** the acts' form says "Touch your security key to sign the drop.", the form of paragraph 2 is disabled, and after 3 seconds the page has not reloaded

#### Scenario: An open form survives a waiting key

- **WHEN** in a browser the person opened the note form of paragraph 2 of a narrative that waits and typed words in it, and then sent Drop from the page's acts, whose key waits and then signs
- **THEN** the page of the answer gives the form of paragraph 2 open, with its words

#### Scenario: A form kept by the page of the answer

- **WHEN** the form of paragraph 3 sends a note with `keep` `p2` and `keep-words` "Name it."
- **THEN** the page at `#p3` gives the form of paragraph 2 open, with "Name it." in its box, and the page asked for after it gives that form closed and empty

#### Scenario: A note on a claim's page whose key waits

- **WHEN** in a browser the key of an accept waits in one tab, and in another the person opened the form of paragraph 2 of a claim's page, typed words in it, and then sent a note on paragraph 3
- **THEN** no box of that page asks for a touch, it shows the note at paragraph 3, and the form of paragraph 2 is open with its words

#### Scenario: An accept whose key waits

- **WHEN** in a browser the person wrote a reason on the form of one batch of "Waiting on you", and sent Accept from the form of a ruling whose key waits
- **THEN** the ruling's batch says "Touch your security key to sign the accept.", inside the window's width, and each other batch's form is disabled; once the key signs, the view gives the ruling no more, and the other batch's form holds its reason

#### Scenario: A reason kept by the view of the answer

- **WHEN** the form of a ruling sends `act=accept` with `keep` `ruling-<other>` and `keep-words` "Not yet: name the owner.", and its key signs
- **THEN** the view gives the form of `<other>` with "Not yet: name the owner." in its reason, and the view asked for after it gives that reason empty

#### Scenario: Try again holds the page

- **WHEN** in a browser the accept of a ruling on "Waiting on you" timed out, and the person presses Try again in the ruling's box, and the key waits
- **THEN** the ruling's batch says "Touch your security key to sign the accept.", the other batches' forms are disabled, and once the key signs the view gives the ruling no more

#### Scenario: An open form survives a sent note

- **WHEN** in a browser the person opened the form of paragraph 2 and typed words in it, and then sent a note on paragraph 3
- **THEN** the page shows the note after paragraph 3 and asked for no touch, and the form of paragraph 2 is open, with its words

### Requirement: A note form is on a whole paragraph

Each note form SHALL hold one text box, the note, with the visible label "Your note on ¶<n>", and no field `selected` and no quote. A note sent from the page SHALL be on its whole paragraph: boom SHALL take no selected words from the form. The page SHALL select, anchor and highlight no words of a paragraph's text. The box of a note that holds selected words, which `boom note --selected` writes, SHALL give them marked, with the words before and after them.

#### Scenario: The note form has one box

- **WHEN** the store registers ada only, Boom's settings name ada's key, and the page of a narrative's version is asked for
- **THEN** the form of paragraph 2 holds one `textarea`, `words`, labelled "Your note on ¶2", the hidden `paragraph`, and no field `selected` and no quote

#### Scenario: A note sent from the page is on its whole paragraph

- **WHEN** the store registers ada only, Boom's settings name ada's key, and the form of paragraph 2 sends the words "Say who could change it." with `selected` `never changed`, words that paragraph 2 holds
- **THEN** the log gets one `noted` entry of ada for paragraph 2 that holds no selected words, boom answers 303 to the page at `#p2`, and the note's box marks no words

#### Scenario: Words selected before the form opens

- **WHEN** in a browser the person selects words of paragraph 1, opens its note form, and sends a note from it
- **THEN** the form shows its one box and no quote, and the note's box after paragraph 1 marks no words

#### Scenario: The note form with the script off

- **WHEN** a browser with its scripts off opens a narrative's page and the note form of paragraph 3
- **THEN** the form shows one text box, labelled "Your note on ¶3", and no field `selected` and no quote

#### Scenario: The note form at a phone's width

- **WHEN** in a browser 390 pixels wide the person opens the note form of the statement, and sends a note
- **THEN** the form shows its one box, the box and its button lie inside the window's width, with no scroll across the page, no box asks for a touch, and the page then shows the note at the statement

#### Scenario: Selected words in a note's box

- **WHEN** ada wrote a note on paragraph 2 with `boom note --selected "never changed"`, and the page of the version is asked for
- **THEN** the note's box gives `<mark>never changed</mark>` between the words before and after it

## ADDED Requirements

### Requirement: A note from the page asks for no key

Boom SHALL write a note that a form of the page sends while it answers the `POST`, ask no key for it, and answer 303 to its place, also while the key of an act waits. No note form SHALL speak of a touch. Where the note is not written, Boom SHALL append nothing, and the place SHALL say why once, with the form open and the person's words in it.

#### Scenario: A note while the key of an act waits

- **WHEN** the key of a ruling's accept waits for a touch, and the form of paragraph 2 of a narrative's page sends a note
- **THEN** boom answers 303 to the page at `#p2`, the log gets the `noted` entry with no signature, and the accept still waits and, once its key signs, counts

#### Scenario: A note that boom refuses

- **WHEN** the form of paragraph 3 sends words that are only spaces, or words that hold an issuer's token
- **THEN** boom answers 303 to the page at `#p3`, which says once why no note was written, with the form open and the words in it, and the log is as before

#### Scenario: A note sent with the script off

- **WHEN** a browser with its scripts off sends a note from the form of paragraph 2 of a claim's page
- **THEN** the form says nothing of a touch, no key is asked, and the page shows the note at paragraph 2

### Requirement: A batch's form gives each note that its send back carries

Each form of a batch's acts SHALL give, above its buttons, each note that the judge's batch gives as `notes`, with its claim and version, its paragraph, its person and its words, and SHALL send the name of each in a field `note`. Where the batch has no such note, it SHALL give none.

#### Scenario: The notes at the form

- **WHEN** the settings name ada's key, ada wrote notes on paragraphs 2 and 3 of a narrative that waits, and `<base>/waiting` or the narrative's page is asked for
- **THEN** the batch's form gives the two notes, each with its paragraph, `ada` and its words, above "Send back, 2 open notes", and holds a field `note` for each

#### Scenario: A note on an earlier version

- **WHEN** a note on a narrative's `<v1>` is answered by no version that stands, `<v2>` answers it and waits, and `<base>/waiting` is asked for
- **THEN** the form of the batch of `<v2>` gives that note, with `<v1>` as its version

### Requirement: The page signs no send back with a note that its form did not give

Where the send back that a form asks for would name a note that no field `note` of the form gives, Boom SHALL ask no key and append nothing. It SHALL answer 303 to the batch's place, which SHALL say once that the batch's open notes changed, and give the batch's form as it now stands, with the reason that the person typed.

#### Scenario: A note written after the page was drawn

- **WHEN** a narrative batch's form gives one note, `boom note` then writes a second note on the narrative, and the form sends `act=send-back` with a reason
- **THEN** no key is asked, nothing is appended, and the batch says that its open notes changed and gives a form with both notes and the reason

#### Scenario: A send back of the notes that the form gave

- **WHEN** a narrative batch's form gives two notes with no signature, sends `act=send-back`, and the key signs
- **THEN** the log gets one `rejected` entry that says `send_back`, names the two notes and carries ada's signature, and it counts

#### Scenario: A note answered after the page was drawn

- **WHEN** a form gives a note that its send back would name no more, and sends `act=send-back` with a reason
- **THEN** the key is asked, and the entry names only the notes that the judge gives
