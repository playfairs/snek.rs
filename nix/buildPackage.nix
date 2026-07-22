{ pkgs, cargoLock, src }:
pkgs.rustPlatform.buildRustPackage {
  pname = "snek-rs";
  version = "0.1.0";
  inherit src cargoLock;
  cargoLock.lockFile = ./../Cargo.lock;
}
