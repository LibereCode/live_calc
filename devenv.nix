{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:
let
  indent_size = 4;
  git_root = config.git.root;
in
{

  # https://devenv.sh/packages/
  packages = with pkgs; [
    git
    bacon # NOTE TIP: run in a split
  ];

  files.".editorconfig" = {
    ini = {
      "*.{rs}" = {
        inherit indent_size;
        indent_type = "space";
      };
    };
    copyMode = "copy";
  };

  # https://devenv.sh/languages/
  languages.rust = {
    enable = true;
    # channel = "nightly";
    components = [
      "rustc"
      "cargo"
      "rustfmt"
      "rust-analyzer"

      "clippy"
      # "miri"
    ];
  };

  scripts = {
    generate_man.exec = ''
      mkdir -p ${git_root}/share/doc && \
      cargo build && \
      ${lib.getExe pkgs.help2man} ${git_root}/target/debug/live_calc > ${git_root}/share/doc/live_calc.man && \
      man --local-file ${git_root}/share/doc/live_calc.man
    '';
  };

  # https://devenv.sh/processes/
  processes = {
    dev.exec = "${lib.getExe pkgs.watchexec} -n -- ls -la";
    clippy.exec = "cargo clippy";
    clippy-pedantic.exec = "${lib.getExe pkgs.watchexec} -n -- clippy-pedantic";
  };
  scripts.clippy-pedantic.exec = "cargo clippy -- -W clippy::pedantic";
  # https://devenv.sh/tasks/
  tasks = {
    # "devenv:enterShell".after = [ "myproj:setup" ];
    "checks:cargo".exec = "cargo check"; # TEST
  };

  /*
     TODO Add treefmt and git-hook to devenv-inputs
    devenv inputs add git-hooks github:cachix/git-hooks.nix
    devenv inputs add treefmt-nix github:numtide/treefmt-nix
  */
  treefmt = {
    enable = true;
    config = {
      programs = {
        nixfmt = {
          enable = true;
          # indent = indent_size;
        };
        rustfmt.enable = true;
        # zizmore.enable = true; # Static Analyzer for GitHub-Actions
      };
    };
  };
  # https://devenv.sh/git-hooks/
  git-hooks.hooks = {
    treefmt.enable = true;
    clippy.enable = true;
  };

  # See full reference at https://devenv.sh/reference/options/
}
