# nix:test: the site holds what the spec site-pages says of it. It is the
# component site of timber's policy, .config/timber.toml, whose one output,
# boom-site.tar.gz, site:archive builds
# (a-site-is-a-component-that-timber-publishes-and-applies). Main's gate in
# sluice's policy, .config/sluice.toml, builds that archive on linux-x64
# on the pool, or requires none of the four archives while GitHub's jobs
# can't start, and timber accepts a version on the pool's verdict of it
# (a-publish-with-verdicts-asks-the-build-seam-for-nothing). Its
# installation live follows beta and deploys it under proto's setup
# through timber's cloudflare_workers to the Worker that site/wrangler.jsonc
# names, at boom.boomdrive.dev, the name astro.config.mjs builds it for
# (boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber;
# each-tools-site-is-served-at-its-own-name-under-boomdrive-dev). The
# policies are read as TOML, wrangler.jsonc as JSON with its comment lines
# left out, and site/moon.yml and astro.config.mjs line by line. Three
# functions, `component`, `gates` and `worker`, one for each requirement,
# give a line for each break; the cases run each on the tree and on copies
# that each case breaks. Nothing here builds or deploys the site.
t:
let
  inherit (t) lib;
  json = builtins.toJSON;

  timber = builtins.fromTOML (builtins.readFile ../../.config/timber.toml);
  sluice = builtins.fromTOML (builtins.readFile ../../.config/sluice.toml);
  wrangler = builtins.fromJSON (
    lib.concatStringsSep "\n" (
      builtins.filter (l: builtins.match " *//.*" l == null) (
        lib.splitString "\n" (builtins.readFile ../../site/wrangler.jsonc)
      )
    )
  );
  lines = file: lib.splitString "\n" (builtins.readFile file);
  moon = lines ../../site/moon.yml;
  astro = lines ../../site/astro.config.mjs;

  name = "boom.boomdrive.dev";
  archive = "site:archive";
  # The program's archives, which main's gate requires with the site's or not
  # at all.
  programs = map (system: "program:dist-${system}") [
    "x86_64-linux"
    "aarch64-linux"
    "aarch64-darwin"
  ];
  forge = "https://github.com/boomdrivedev/boom/.github/workflows/sluice.yml@refs/heads/main";

  # A line for each break of the site-pages requirement `The site is a
  # component of timber's policy` in `policy`, timber's, and `tasks`, the
  # lines of site/moon.yml.
  component =
    policy: tasks:
    let
      sites = builtins.filter (c: (c.name or null) == "site") (policy.component or [ ]);
      site = if sites == [ ] then { } else builtins.head sites;
      outputs = (policy.build or { }).outputs or { };
      packed = lib.concatMap (c: c.outputs or [ ]) (policy.component or [ ]);
    in
    t.expect (sites != [ ]) "[[component]] site is not declared"
    ++ t.expect (
      (site.outputs or null) == [ "boom-site.tar.gz" ]
    ) "[[component]] site: outputs is ${json (site.outputs or null)}, not [\"boom-site.tar.gz\"]"
    ++
      t.expect ((site.projections or null) == { "boom-site.tar.gz" = "file"; })
        "[[component]] site: projections is ${
          json (site.projections or null)
        }, not boom-site.tar.gz as a file"
    ++ t.expect (
      (site.prefix or null) == "site-v"
    ) "[[component]] site: prefix is ${json (site.prefix or null)}, not \"site-v\""
    ++
      lib.concatMap
        (
          path:
          t.expect (lib.elem path (
            site.paths or [ ]
          )) "[[component]] site: paths hold no ${path}, which site:archive reads"
        )
        [
          "site/**"
          ".prototools"
        ]
    ++
      t.expect (((outputs."boom-site.tar.gz" or { }).task or null) == archive)
        "[build.outputs.\"boom-site.tar.gz\"] task is ${
          json ((outputs."boom-site.tar.gz" or { }).task or null)
        }, not ${archive}"
    ++ lib.concatMap (
      output:
      t.expect (lib.elem output packed) "[build.outputs] names ${output}, which no component packs"
    ) (builtins.attrNames outputs)
    ++ t.expect (lib.elem "  archive:" tasks) "site/moon.yml has no task archive"
    ++ t.expect (lib.elem "    outputs: ['archive/boom-site.tar.gz']" tasks) "site/moon.yml's task archive does not output archive/boom-site.tar.gz";

  # A line for each break of the site-pages requirement `Main's gate builds
  # the site's archive on the pool` in `gates`, sluice's policy, and
  # `policy`, timber's.
  gates =
    gates: policy:
    let
      branch =
        at:
        let
          rule = (gates.branches or { }).${at} or { };
        in
        t.expect (((rule.systems_for or { }).${archive} or null) == [ "linux-x64" ])
          "[branches.\"${at}\".systems_for] ${archive} is ${
            json ((rule.systems_for or { }).${archive} or null)
          }, not [\"linux-x64\"]"
        ++ t.expect (lib.elem "forge" (
          rule.trust or [ ]
        )) "[branches.\"${at}\"] trust is ${json (rule.trust or null)}, without forge";
      main = (gates.branches or { }).main or { };
      pool = (gates.pools or { }).forge or { };
      signer = (policy.signers or { }).forge or { };
      verdict = builtins.filter (r: (r.kind or null) == "verdict" && (r.check or null) == archive) (
        (policy.acceptance or { }).require or [ ]
      );
    in
    t.expect (
      lib.elem archive (main.require or [ ])
      || (main ? require && lib.intersectLists programs main.require == [ ])
    ) "[branches.\"main\"] require is ${json (main.require or null)}, without ${archive}"
    ++ branch "main"
    ++ branch "bolt/*"
    ++ t.expect (
      (pool.runners or { }) ? "linux-x64"
    ) "[pools.forge] runners is ${json (pool.runners or null)}, with no runner of linux-x64"
    ++ t.expect (
      (signer.workflow or null) == forge
    ) "[signers.forge] workflow is ${json (signer.workflow or null)}, not ${forge}"
    ++ t.expect (lib.elem archive (
      signer.checks or [ ]
    )) "[signers.forge] checks is ${json (signer.checks or null)}, without ${archive}"
    ++
      t.expect (lib.any (r: r.signers or [ ] == [ "forge" ]) verdict)
        "[acceptance] requires no verdict of ${archive} by forge: ${
          json ((policy.acceptance or { }).require or null)
        }";

  # A line for each break of the site-pages requirement `The site's Worker
  # follows beta` in `policy`, timber's, `worker`, wrangler.jsonc read as
  # JSON, and `config`, the lines of astro.config.mjs.
  worker =
    policy: worker: config:
    let
      live = ((policy.installations or { }).site or { }).live or { };
    in
    t.expect (
      (live.channel or null) == "beta"
    ) "[installations.site.live] channel is ${json (live.channel or null)}, not \"beta\""
    ++ t.expect (
      (live.runs or null) == { ci = "github-actions"; }
    ) "[installations.site.live] runs is ${json (live.runs or null)}, not { ci = \"github-actions\" }"
    ++ t.expect (
      (live.setup or null) == "proto"
    ) "[installations.site.live] setup is ${json (live.setup or null)}, not \"proto\""
    ++
      t.expect
        (
          (live.target or null) == {
            cloudflare_workers = {
              folder = "site";
              archive = "boom-site.tar.gz";
              credentials.CLOUDFLARE_API_TOKEN = "cloudflare-sites";
            };
          }
        )
        "[installations.site.live] target is ${json (live.target or null)}, not cloudflare_workers of boom-site.tar.gz from site with the credential cloudflare-sites"
    ++ t.expect (
      (worker.name or null) == "boom-site"
    ) "site/wrangler.jsonc names the Worker ${json (worker.name or null)}, not \"boom-site\""
    ++
      t.expect
        (
          (worker.routes or null) == [
            {
              pattern = name;
              custom_domain = true;
            }
          ]
        )
        "site/wrangler.jsonc routes are ${json (worker.routes or null)}, not ${name} alone as a custom domain"
    ++ t.expect (lib.elem "  site: \"https://${name}\"," config) "site/astro.config.mjs builds the site for another site than https://${name}"
    ++ map (l: "site/astro.config.mjs builds the site under a base: ${lib.trim l}") (
      builtins.filter (l: builtins.match " *base: .*" l != null) config
    );
in
{
  "The site is a component of timber's policy" = component timber moon;

  "Main's gate builds the site's archive on the pool" = gates sluice timber;

  "The site's Worker follows beta" = worker timber wrangler astro;

  "A site with another output" = t.named [ "[[component]]" "site" "outputs" ] (component (
    timber
    // {
      component = map (
        c: if c.name == "site" then c // { outputs = [ "site.zip" ]; } else c
      ) timber.component;
    }
  ) moon) "where the site's output is site.zip";

  "A site built by site:build" = t.named [ "task" "site:build" ] (component (lib.recursiveUpdate
    timber
    {
      build.outputs."boom-site.tar.gz".task = "site:build";
    }
  ) moon) "where the site's archive is site:build's";

  "A task for no component's output" = t.named [ "[build.outputs]" "boom.tar.gz" ] (component (
    lib.recursiveUpdate
      timber
      { build.outputs."boom.tar.gz".task = "boom:dist"; }
  ) moon) "where [build.outputs] names boom.tar.gz";

  "Main's gate with the program's archives alone" = t.named [ "[branches.\"main\"]" "require" ] (gates
    (lib.recursiveUpdate sluice {
      branches.main.require = [
        "#check-static"
        "#check-fast"
      ]
      ++ programs;
    })
    timber
  ) "where main's gate requires the program's archives and not site:archive";

  "An archive built on deneb" = t.named [ "[branches.\"main\".systems_for]" ] (gates (
    lib.recursiveUpdate
      sluice
      {
        branches.main.systems_for.${archive} = [ "macos-arm64" ];
      }
  ) timber) "where main builds the archive on macos-arm64";

  "No verdict of the archive" = t.named [ "[acceptance]" "verdict" ] (gates sluice (
    timber // { acceptance.require = [ (builtins.head timber.acceptance.require) ]; }
  )) "where the acceptance asks no verdict of the archive";

  "A Worker that follows stable" = t.named [ "[installations.site.live]" "channel" ] (worker (
    lib.recursiveUpdate
      timber
      { installations.site.live.channel = "stable"; }
  ) wrangler astro) "where the site's Worker follows stable";

  "A Worker at the organization's github.io" = t.named [ "site/wrangler.jsonc" "routes" ] (worker
    timber
    (
      wrangler
      // {
        routes = [
          {
            pattern = "boomdrivedev.github.io";
            custom_domain = true;
          }
        ];
      }
    )
    astro
  ) "where the Worker's route is boomdrivedev.github.io";

  "A site under a base" = t.named [ "site/astro.config.mjs" "base" ] (worker timber wrangler (
    astro ++ [ "  base: \"/boom\"," ]
  )) "where astro.config.mjs builds the site under /boom";
}
