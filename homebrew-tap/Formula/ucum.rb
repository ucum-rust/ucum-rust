class Ucum < Formula
  desc "Validate and convert UCUM (Unified Code for Units of Measure) units"
  homepage "https://ucum-rust.github.io"
  url "https://static.crates.io/crates/ucum-cli/ucum-cli-0.2.0.crate"
  sha256 "dc02e4a44164fa11bd65bc04e7a779c684b06ddc0462fd0f7c57047533019b07"
  license any_of: ["MIT", "Apache-2.0", "BSD-3-Clause", "GPL-2.0-only", "GPL-3.0-only"]

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    assert_equal "2.54", shell_output("#{bin}/ucum convert 1 '[in_i]' cm").strip
    assert_match "ucum #{version}", shell_output("#{bin}/ucum --version")
  end
end
