{
  description = "ethos-zero — the ethos schema language, version zero";

  inputs = {
    base.url = "git+https://github.com/LiGoldragon/build-base?ref=refs/heads/main&rev=a019d3d7daedec5f799fbd11ec85b432a36eb15a";
    # The released compiler that generated the two modules needed to build
    # this compiler.  They remain at 39 until their dependency contracts move.
    bootstrap-39 = {
      url = "github:LiGoldragon/ethos-zero/480fa443347b03aaf6fdf82a0284cfd9daece79c";
      inputs.base.follows = "base";
    };
    # The dependencies' own ethos declarations, read by the built tool as a check.
    protos = {
      url = "github:LiGoldragon/protos/e1d7e966f5c2fbaa62c6fa543f1717f461eaa2a3";
      flake = false;
    };
    datom-codec = {
      url = "github:LiGoldragon/datom-codec/f95dddeecaddf1a2ce9314e653c68862cc575e4d";
      flake = false;
    };
  };

  # Cargo.nix is generated from Cargo.lock by the build base's crate2nix and
  # committed, so evaluation imports no derivation:
  #   nix run github:LiGoldragon/build-base#crate2nix -- generate
  outputs =
    {
      self,
      base,
      bootstrap-39,
      protos,
      datom-codec,
    }:
    base.lib.workspaceOutputs {
      cargoNix = ./Cargo.nix;
      extraChecks =
        {
          pkgs,
          toolchain,
          workspace,
          binaries,
          buildRustCrateForPkgsFor,
          ...
        }:
        let
          lib = pkgs.lib;
          manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);
          src = lib.cleanSourceWith {
            src = lib.cleanSource ./.;
            filter = path: type: lib.cleanSourceFilter path type;
            name = "source";
          };
          # The member's library, whose dependencies the generated crates
          # link, and its binaries, which generate them.
          library = workspace.workspaceMembers."ethos-zero".build;
          package = binaries "ethos-zero" [ "default" ];
          bootstrapPackage = bootstrap-39.packages.${pkgs.system}.ethos-zero;
          # The base's crate builder, under the feature-set name the
          # package's own build takes.
          buildRustCrateForPkgs = buildRustCrateForPkgsFor {
            packageId = workspace.workspaceMembers."ethos-zero".packageId;
            features = [ "default" ];
            runTests = false;
          };
          # The real Signal 14 library is a dev-only dependency.  Resolve the
          # member's test graph to obtain exactly that library derivation,
          # without adding Signal to the production compiler.
          testCrates = workspace.internal.builtRustCratesWithFeatures {
            packageId = workspace.workspaceMembers."ethos-zero".packageId;
            features = [ "default" ];
            buildRustCrateForPkgsFunc = buildRustCrateForPkgsFor {
              packageId = workspace.workspaceMembers."ethos-zero".packageId;
              features = [ "default" ];
              runTests = true;
            };
            runTests = true;
          };
          signalCrate = testCrates.crates.signal;
          # The operator's configuration directory the built tool reads: the
          # file nexus/ethos-zero.datom, which holds the limits. A build has
          # HOME=/homeless-shelter and no XDG_CONFIG_HOME, so each check that
          # runs the tool sets XDG_CONFIG_HOME to this directory.
          configuration = ./checks/configuration;
          # These limits run inside each derivation, so test children inherit them.
          resourcePolicy = ''
            ulimit -v 8388608
          '';

          # A crate made of what the built tool generates from the fixtures,
          # built as its own derivation by the base's buildRustCrate. Its
          # dependencies are the very crate derivations ethos-zero links.
          fixtures = lib.fileset.toSource {
            root = ./fixtures;
            fileset = ./fixtures;
          };
          linked =
            name:
            lib.findFirst (dependency: dependency.crateName == name)
              (throw "ethos-zero links no ${name}")
              library.dependencies;
          rkyv = linked "rkyv";
          datomCodec = linked "datom-codec";
          protosCrate = linked "protos";
          generatedCrate =
            {
              name,
              declarations ? [ ],
              nexus ? "",
              libPath ? "src/lib.rs",
              root ? "",
              features ? [ ],
              dependencies,
              buildTests ? false,
            }:
            (buildRustCrateForPkgs pkgs) {
              crateName = name;
              version = "0.1.0";
              edition = manifest.package.edition;
              src = pkgs.runCommand "${name}-source" {
                inherit
                  package
                  fixtures
                  root
                  declarations
                  nexus
                  configuration
                  ;
              } (builtins.readFile ./checks/generated-source.sh);
              inherit libPath features buildTests;
              # Every generated Signal and Library composes a handshake with
              # the real Signal protocol, under datom and non-datom builds.
              dependencies = dependencies ++ [ signalCrate ];
            };
          # Runs the test binaries of a generated crate's test build.
          runTests =
            name: build:
            pkgs.runCommand name { } ''
              ${resourcePolicy}
              for binary in ${build}/tests/*; do
                echo "running $(basename "$binary")"
                "$binary"
              done
              touch "$out"
            '';
          # A generated Signal contract built without its datom feature, and
          # with no datom-codec anywhere in its dependency graph.
          withoutDatom =
            name: declaration:
            let
              crate = generatedCrate {
                inherit name;
                declarations = [ declaration ];
                libPath = "generated/${lib.removeSuffix ".ethos" (baseNameOf declaration)}.rs";
                dependencies = [ rkyv ];
              };
              graph = map (dependency: dependency.crateName) crate.completeDeps;
            in
            pkgs.runCommand name { inherit crate; graph = toString graph; } ''
              echo "$crate depends on: $graph"
              for dependency in $graph; do
                if [ "$dependency" = datom-codec ]; then
                  echo "$crate has datom-codec in its dependency graph" >&2
                  exit 1
                fi
              done
              touch "$out"
            '';
          # The Flow Nexus contract under a feature set, its test build.
          flowContract =
            features: dependencies:
            generatedCrate {
              name = "flow-contract";
              declarations = map (stem: "print/flow-${stem}.ethos") [
                "library"
                "signal"
                "memory"
              ];
              root = ./tests/flow-contract/lib.rs;
              inherit features dependencies;
              buildTests = true;
            };
          # The Tally Nexus's roots generated together, under a feature set.
          nexusContract =
            features: dependencies:
            generatedCrate {
              name = "nexus-contract";
              nexus = "nexus/tally";
              root = ./tests/nexus-contract/lib.rs;
              inherit features dependencies;
              buildTests = true;
            };
          # Two Libraries generated together, one declaring a word newtype and
          # the other a map keyed by it, under a feature set, their test build.
          keyedContract =
            features: dependencies:
            generatedCrate {
              name = "keyed-contract";
              nexus = "nexus/keyed-locks";
              root = ./tests/keyed-contract/lib.rs;
              inherit features dependencies;
              buildTests = true;
            };
          digestContract =
            (buildRustCrateForPkgs pkgs) {
              crateName = "digest-contract";
              version = "0.1.0";
              edition = manifest.package.edition;
              src = pkgs.runCommand "digest-contract-source" {
                inherit package configuration;
                suite = ./tests/digest-contract;
              } (builtins.readFile ./checks/digest-contract.sh);
              dependencies = [
                rkyv
                signalCrate
              ];
              buildTests = true;
            };
        in
        {
          nexus-contract = runTests "nexus-contract" (nexusContract [ ] [ rkyv ]);
          nexus-contract-datom = runTests "nexus-contract-datom" (
            nexusContract [ "datom" ] [
              rkyv
              datomCodec
            ]
          );
          signal-without-datom = withoutDatom "signal-without-datom" "orchestrate.ethos";
          operation-free-signal-without-datom = withoutDatom "operation-free-signal-without-datom" "empty-signal.ethos";
          map-without-datom = withoutDatom "map-without-datom" "map-locks.ethos";
          keyed-contract = runTests "keyed-contract" (keyedContract [ ] [ rkyv ]);
          keyed-contract-datom = runTests "keyed-contract-datom" (
            keyedContract [ "datom" ] [
              rkyv
              datomCodec
              protosCrate
            ]
          );
          flow-contract = runTests "flow-contract" (flowContract [ ] [ rkyv ]);
          flow-contract-datom = runTests "flow-contract-datom" (
            flowContract [ "datom" ] [
              rkyv
              datomCodec
            ]
          );
          digest-contract = runTests "digest-contract" digestContract;
          bootstrap-39 = pkgs.runCommand "ethos-zero-bootstrap-39"
            {
              package = bootstrapPackage;
              inherit configuration src;
              root = src;
            }
            ''
              ${resourcePolicy}
              ${builtins.readFile ./checks/bootstrap-39.sh}
            '';
          fmt = pkgs.runCommand "ethos-zero-fmt" { nativeBuildInputs = [ toolchain ]; inherit src; } ''
            ${resourcePolicy}
            cd "$src"
            find src tests -name '*.rs' -print0 | xargs -0 rustfmt --check --edition 2024
            touch "$out"
          '';
          dependency-ethos = pkgs.runCommand "ethos-zero-dependency-ethos"
            {
              inherit package configuration;
              declarations = [
                "${protos}/protos.ethos"
                "${protos}/protos-kinds.ethos"
                "${datom-codec}/datom-codec.ethos"
                "${datom-codec}/datom-codec-kinds.ethos"
              ];
            }
            ''
              ${resourcePolicy}
              ${builtins.readFile ./checks/dependency-ethos.sh}
            '';
          no-free-functions = pkgs.runCommand "ethos-zero-no-free-functions" { inherit src; } ''
            ${resourcePolicy}
            ${builtins.readFile ./checks/no-free-functions.sh}
          '';
          no-inherent-methods = pkgs.runCommand "ethos-zero-no-inherent-methods" { inherit src; } ''
            ${resourcePolicy}
            ${builtins.readFile ./checks/no-inherent-methods.sh}
          '';
        };
    };
}
