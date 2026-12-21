{
  aws-lc,
  openssl,
  pkg-config,
  protobuf,
  rustPackages_1_100,
  zed-editor,
  zstd,
}:
rustPackages_1_100.rustPlatform.buildRustPackage {
  pname = "zed-collab";
  inherit (zed-editor) version;
  inherit (zed-editor) src;

  inherit (zed-editor) cargoDeps;

  patches = [./zed-cloud-url.patch];

  postPatch = ''
    rm .cargo/config.toml
  '';

  nativeBuildInputs = [
    pkg-config
    protobuf
  ];
  buildInputs = [
    aws-lc
    openssl
    zstd
  ];

  cargoBuildFlags = ["--package=collab"];

  doCheck = false;

  meta =
    zed-editor.meta
    // {
      description = "Collaboration server from the Zed source distribution";
      mainProgram = "collab";
    };
}
