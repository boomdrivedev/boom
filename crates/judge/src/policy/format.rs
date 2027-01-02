// Written by `moon run boom:policy-format` from the pinned set: change no line by hand.

/// The format of a policy that Boom reads.
pub const FORMAT: u64 = 4;

/// The published schema of that format, byte for byte.
pub const SCHEMA: &str = r##"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "Boomdrive policy, format 4",
  "description": "A policy of format 4: each key of format 3 with its meaning, but for its tiers: testing_tier stands in place of default_tier, planning_tier stands beside it, and an entry of paths gives either or both in place of tier. A testing tier says what each gate requires, by the tables of tier; a planning tier says how much is planned before a unit is built, and has no table. A repository's own file names the plugins' policies it adds; a plugin's policy names its plugin, and holds only the checks it requires at the gates of the testing tiers it names, so it only adds. It admits format 4 alone and refuses every key it does not define, so a policy that uses a later format's key names that format.",
  "type": "object",
  "required": [
    "format"
  ],
  "additionalProperties": false,
  "properties": {
    "format": {
      "description": "The format's version.",
      "const": 4
    },
    "extends": {
      "description": "The one policy this one extends, \"<owner>/<name>@<version>\", the exact version of its release.",
      "type": "string",
      "pattern": "^[a-z0-9][a-z0-9-]*/[a-z0-9][a-z0-9-]*@(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$"
    },
    "adds": {
      "description": "In a repository's own file, the plugins' policies it adds, each \"<plugin>/<name>@<version>\", the exact version of the plugin's release.",
      "type": "array",
      "minItems": 1,
      "uniqueItems": true,
      "items": {
        "type": "string",
        "pattern": "^[a-z0-9][a-z0-9-]*/[a-z0-9][a-z0-9-]*@(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$"
      }
    },
    "testing_tier": {
      "description": "The file's default testing tier, for each path that no [[paths]] entry gives one. It replaces the default of the policy that the file extends.",
      "$ref": "#/definitions/testing_tier"
    },
    "planning_tier": {
      "description": "The file's default planning tier, for each path that no [[paths]] entry gives one. It replaces the default of the policy that the file extends. Where neither gives one, it is auto.",
      "$ref": "#/definitions/planning_tier"
    },
    "paths": {
      "description": "In a repository's own file, the testing tier, the planning tier or both of the paths each entry matches.",
      "type": "array",
      "items": {
        "$ref": "#/definitions/paths"
      }
    },
    "tier": {
      "description": "What each testing tier requires at each gate, by the testing tier's name. No planning tier has a table.",
      "type": "object",
      "propertyNames": {
        "$ref": "#/definitions/testing_tier"
      },
      "additionalProperties": {
        "$ref": "#/definitions/gates"
      }
    },
    "plugin": {
      "description": "In a plugin's policy, the plugin's name, a lower-case word: the policy only adds.",
      "type": "string",
      "pattern": "^[a-z0-9][a-z0-9-]*$"
    }
  },
  "definitions": {
    "testing_tier": {
      "description": "A testing tier, which says what each gate requires. From the lightest to the strictest: low, standard, critical.",
      "enum": [
        "low",
        "standard",
        "critical"
      ]
    },
    "planning_tier": {
      "description": "A planning tier, which says what comes before a unit's build. From the lightest to the strictest: none, no plan; auto, the agent writes a plan and the build starts by itself; manual, a person reads the plan and lets the build start.",
      "enum": [
        "none",
        "auto",
        "manual"
      ]
    },
    "paths": {
      "type": "object",
      "required": [
        "match"
      ],
      "additionalProperties": false,
      "properties": {
        "match": {
          "description": "Globs over the repository's paths, ** for any depth.",
          "type": "array",
          "minItems": 1,
          "items": {
            "type": "string",
            "minLength": 1
          }
        },
        "testing_tier": {
          "description": "The testing tier the matched paths take.",
          "$ref": "#/definitions/testing_tier"
        },
        "planning_tier": {
          "description": "The planning tier the matched paths take.",
          "$ref": "#/definitions/planning_tier"
        }
      },
      "anyOf": [
        {
          "required": [
            "testing_tier"
          ]
        },
        {
          "required": [
            "planning_tier"
          ]
        }
      ]
    },
    "gates": {
      "description": "One testing tier's gates, the seven of format 1 alone.",
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "submit": {
          "$ref": "#/definitions/submit"
        },
        "bolt": {
          "$ref": "#/definitions/promotion"
        },
        "main": {
          "$ref": "#/definitions/promotion"
        },
        "beta": {
          "$ref": "#/definitions/promotion"
        },
        "stable": {
          "$ref": "#/definitions/stable"
        },
        "deploy": {
          "$ref": "#/definitions/deploy"
        },
        "flaky": {
          "$ref": "#/definitions/flaky"
        }
      }
    },
    "require": {
      "description": "The checks the gate requires, each a moon tag written #<tag>.",
      "type": "array",
      "uniqueItems": true,
      "items": {
        "type": "string",
        "pattern": "^#[a-z0-9][a-z0-9_-]*$"
      }
    },
    "policy": {
      "description": "auto: the gate moves once each required check passes; manual: it waits for its approvals as well.",
      "enum": [
        "auto",
        "manual"
      ]
    },
    "approvers": {
      "description": "The teams of the account whose members may approve, each written @<name>.",
      "type": "array",
      "minItems": 1,
      "uniqueItems": true,
      "items": {
        "type": "string",
        "pattern": "^@[a-z0-9][a-z0-9_-]*$"
      }
    },
    "approvals": {
      "description": "How many approvals a manual gate waits for, one from each person: 1 where unset.",
      "type": "integer",
      "minimum": 1
    },
    "soak_time": {
      "description": "How long a version soaks, a time that names no installation: a whole number and m, h or d.",
      "type": "string",
      "pattern": "^[1-9][0-9]*[mhd]$"
    },
    "approvals_on_a_manual_gate_alone": {
      "description": "A gate whose policy is auto, by its own key or by default, asks for no approval.",
      "if": {
        "not": {
          "required": [
            "policy"
          ],
          "properties": {
            "policy": {
              "const": "manual"
            }
          }
        }
      },
      "then": {
        "propertyNames": {
          "not": {
            "const": "approvals"
          }
        }
      }
    },
    "soak_time_beside_a_canary_alone": {
      "description": "A deploy that takes no installation first has none to soak on.",
      "if": {
        "not": {
          "required": [
            "canary"
          ],
          "properties": {
            "canary": {
              "const": true
            }
          }
        }
      },
      "then": {
        "propertyNames": {
          "not": {
            "const": "soak_time"
          }
        }
      }
    },
    "submit": {
      "description": "The agent's checks before it submits.",
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "require": {
          "$ref": "#/definitions/require"
        }
      }
    },
    "promotion": {
      "description": "A merge into a bolt, a merge onto main, or beta.",
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "require": {
          "$ref": "#/definitions/require"
        },
        "policy": {
          "$ref": "#/definitions/policy"
        },
        "approvers": {
          "$ref": "#/definitions/approvers"
        },
        "approvals": {
          "$ref": "#/definitions/approvals"
        }
      },
      "allOf": [
        {
          "$ref": "#/definitions/approvals_on_a_manual_gate_alone"
        }
      ]
    },
    "stable": {
      "description": "stable, which can wait for a time on beta.",
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "require": {
          "$ref": "#/definitions/require"
        },
        "policy": {
          "$ref": "#/definitions/policy"
        },
        "approvers": {
          "$ref": "#/definitions/approvers"
        },
        "approvals": {
          "$ref": "#/definitions/approvals"
        },
        "soak_time": {
          "description": "The least time that the repository's stable channel waits on the installation that its beta channel updates.",
          "$ref": "#/definitions/soak_time"
        }
      },
      "allOf": [
        {
          "$ref": "#/definitions/approvals_on_a_manual_gate_alone"
        }
      ]
    },
    "deploy": {
      "description": "A deploy to the installations, which can take one first.",
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "require": {
          "$ref": "#/definitions/require"
        },
        "policy": {
          "$ref": "#/definitions/policy"
        },
        "approvers": {
          "$ref": "#/definitions/approvers"
        },
        "approvals": {
          "$ref": "#/definitions/approvals"
        },
        "canary": {
          "description": "true: one installation takes the version first, and the rest after it.",
          "type": "boolean"
        },
        "soak_time": {
          "description": "The least time that the rest wait on the first installation.",
          "$ref": "#/definitions/soak_time"
        }
      },
      "allOf": [
        {
          "$ref": "#/definitions/approvals_on_a_manual_gate_alone"
        },
        {
          "$ref": "#/definitions/soak_time_beside_a_canary_alone"
        }
      ]
    },
    "flaky": {
      "description": "How a flaky test reads.",
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "reads": {
          "description": "pass: a test that failed and then passed reads as a pass, and is reported; quarantine: it is quarantined through the gate.",
          "enum": [
            "pass",
            "quarantine"
          ]
        },
        "policy": {
          "$ref": "#/definitions/policy"
        },
        "approvers": {
          "$ref": "#/definitions/approvers"
        },
        "approvals": {
          "$ref": "#/definitions/approvals"
        }
      },
      "allOf": [
        {
          "$ref": "#/definitions/approvals_on_a_manual_gate_alone"
        },
        {
          "description": "A flaky test that reads as a pass passes no gate, so it takes no policy.",
          "if": {
            "required": [
              "reads"
            ],
            "properties": {
              "reads": {
                "const": "pass"
              }
            }
          },
          "then": {
            "propertyNames": {
              "enum": [
                "reads"
              ]
            }
          }
        }
      ]
    },
    "plugin_tiers": {
      "description": "A plugin's testing tiers, one or more, each holding the gates at which it requires its checks.",
      "type": "object",
      "minProperties": 1,
      "additionalProperties": {
        "$ref": "#/definitions/plugin_gates"
      }
    },
    "plugin_gates": {
      "description": "One testing tier's gates in a plugin's policy, one or more, each but flaky.",
      "type": "object",
      "minProperties": 1,
      "additionalProperties": false,
      "properties": {
        "submit": {
          "$ref": "#/definitions/plugin_gate"
        },
        "bolt": {
          "$ref": "#/definitions/plugin_gate"
        },
        "main": {
          "$ref": "#/definitions/plugin_gate"
        },
        "beta": {
          "$ref": "#/definitions/plugin_gate"
        },
        "stable": {
          "$ref": "#/definitions/plugin_gate"
        },
        "deploy": {
          "$ref": "#/definitions/plugin_gate"
        }
      }
    },
    "plugin_gate": {
      "description": "A gate of a plugin's policy: the checks it requires, one or more, and nothing else.",
      "type": "object",
      "required": [
        "require"
      ],
      "additionalProperties": false,
      "properties": {
        "require": {
          "allOf": [
            {
              "$ref": "#/definitions/require"
            }
          ],
          "minItems": 1
        }
      }
    }
  },
  "allOf": [
    {
      "description": "A plugin's policy holds format, plugin and its tiers' gates alone, so it only adds.",
      "if": {
        "required": [
          "plugin"
        ]
      },
      "then": {
        "required": [
          "tier"
        ],
        "propertyNames": {
          "enum": [
            "format",
            "plugin",
            "tier"
          ]
        },
        "properties": {
          "tier": {
            "$ref": "#/definitions/plugin_tiers"
          }
        }
      }
    }
  ]
}
"##;
