let
  inherit (builtins) fromJSON readFile;

  lock = fromJSON (readFile ./flake.lock);
  namedNode = lock.nodes.${lock.nodes.root.inputs.nixpkgs}.locked;
  nixpkgs = fetchTarball {
    url =
      namedNode.url or "https://github.com/${namedNode.owner}/${namedNode.repo}/archive/${namedNode.rev}.tar.gz";
    sha256 = namedNode.narHash;
  };
in
{
  pkgs ? import nixpkgs { },
}:
let
  package = pkgs.callPackage ./nix/package.nix { };
in
{
  inherit package;

  overlay = final: prev: {
    plfin = final.callPackage ./nix/package.nix { };
  };
}
