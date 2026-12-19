"""Confirm the existing stable engine can be served without credentials on both hosts."""
from release_files import GH, VB, check, sha
from publish import request

if __name__ == "__main__":
    # Use a fixed published baseline so a retry can recover a partial two-host release.
    tag = "v1.1.0"
    name = f"VIctory-Suspect-{tag}.zip"
    for host in (GH, VB):
        data = request(f"{host}/releases/download/{tag}/{name}", binary=True)
        check(sha(data) == "8e711c16b53ef0da0250ad11737becf34701f39aeb281dcca343c61bb05ae2fe",
              f"Engine mismatch at {host}")
        print(f"Verified the runtime seed at {host}")
