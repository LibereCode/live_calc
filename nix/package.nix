{
  self,
  inputs,
  ...
}:
{
  perSystem =
    {
      config,
      pkgs,
      lib,
      ...
    }:
    {
      packages = {
        ## NOTE Using default packageWrapping
        basic = pkgs.rustPlatform.buildRustPackage (finalAttrs: {
          pname = "live_calc";
          version = "0.3.2";
          src = self;
          cargoHash = "sha256-y0+72qIyYEghgdZPU6SDaRR/0hffRG+GuwMYOUF8GF0=";
          meta = with lib; {
            description = "A live tui calculater, written in rust. Uses ratatui for tui.";
            license = licenses.eupl12;
            maintainers = [ ];
          };
          postInstall = ''install -D --mode=644 "$src/share/doc/live_calc.man" "$out/share/man/man1/live_calc.1"'';
        });

        ## $ nix build .
        default = config.packages.my-crate; # Crane
      };
    };
}
