# The world engine's native programs: noitaworld (PNG renders, soak test) and noitaworld-wallpaper (the living
# Wayland wallpaper). From a checkout or a flake input of this repo:
#   pkgs.callPackage "${pixel_design_system}/kit/desktop/noitaworld.nix" { }
{
  lib,
  rustPlatform,
  libglvnd,
  wayland,
}:

let
  root = ../..;
in
rustPlatform.buildRustPackage {
  pname = "noitaworld";
  version = (lib.importTOML (root + "/Cargo.toml")).workspace.package.version;

  # only the Cargo workspace (the wasm crate is a member, so it comes along but is not built here)
  src = lib.fileset.toSource {
    inherit root;
    fileset = lib.fileset.unions [
      (root + "/Cargo.toml")
      (root + "/Cargo.lock")
      (root + "/core/noitaworld")
      (root + "/core/noitaworld-wasm")
      (root + "/tools/noitaworld-cli")
      (root + "/kit/desktop/noitaworld-wallpaper")
    ];
  };
  cargoLock.lockFile = root + "/Cargo.lock";

  cargoBuildFlags = [ "-p" "noitaworld-cli" "-p" "noitaworld-wallpaper" ];
  cargoTestFlags = [ "-p" "noitaworld" "-p" "noitaworld-wallpaper" ];

  # the wallpaper dlopen()s EGL/GLES (glvnd, which finds the system's Mesa) and libwayland-client/-egl
  postFixup = ''
    patchelf --add-rpath ${lib.makeLibraryPath [ libglvnd wayland ]} $out/bin/noitaworld-wallpaper
  '';

  meta = {
    description = "Seeded, living falling-sand pixel worlds: PNG renderer and Wayland live wallpaper";
    mainProgram = "noitaworld-wallpaper";
    platforms = lib.platforms.linux;
  };
}
