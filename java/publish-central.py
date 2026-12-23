"""Sign tested Maven artifacts and upload a bundle through the Central Publisher API."""

import base64
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import urllib.error
import urllib.request
import uuid
import xml.etree.ElementTree as ET
import zipfile


def publish():
    """Build a signed bundle from the replayed jars and publish it once."""
    names = ("CENTRAL_USERNAME", "CENTRAL_PASSWORD", "GPG_PRIVATE_KEY", "GPG_PASSPHRASE")
    for name in names:
        if not os.environ.get(name):
            raise SystemExit(f"Maven Central publish requires secret {name}")
    root = ET.parse("java/pom.xml").getroot()
    version = root.findtext("{http://maven.apache.org/POM/4.0.0}version")
    stem = f"ricemath-optim-small-{version}"
    with tempfile.TemporaryDirectory(prefix="maven-central-") as temporary:
        work = Path(temporary)
        keyring = work / "gnupg"
        keyring.mkdir(mode=0o700)
        gpg = ["gpg", "--homedir", str(keyring), "--batch", "--yes"]
        subprocess.run(
            [*gpg, "--import"], input=os.environ["GPG_PRIVATE_KEY"].encode(), check=True,
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        folder = work / "bundle/com/ricemath/ricemath-optim-small" / version
        folder.mkdir(parents=True)
        shutil.copyfile("java/pom.xml", folder / f"{stem}.pom")
        for suffix in (".jar", "-sources.jar", "-javadoc.jar"):
            shutil.copyfile(Path("java/target") / f"{stem}{suffix}", folder / f"{stem}{suffix}")
        for artifact in sorted(folder.iterdir()):
            subprocess.run(
                [*gpg, "--pinentry-mode", "loopback", "--passphrase-fd", "0",
                 "--armor", "--detach-sign", str(artifact)],
                input=(os.environ["GPG_PASSPHRASE"] + "\n").encode(), check=True,
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            )
        for artifact in sorted(folder.iterdir()):
            for algorithm in ("md5", "sha1", "sha256", "sha512"):
                digest = hashlib.new(algorithm, artifact.read_bytes(), usedforsecurity=False).hexdigest()
                artifact.with_name(artifact.name + "." + algorithm).write_text(digest, encoding="ascii")
        archive = work / "bundle.zip"
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
            for artifact in sorted(folder.iterdir()):
                bundle.write(artifact, artifact.relative_to(work / "bundle"))
        boundary = uuid.uuid4().hex
        body = (
            f'--{boundary}\r\nContent-Disposition: form-data; name="bundle"; '
            'filename="bundle.zip"\r\nContent-Type: application/zip\r\n\r\n'
        ).encode() + archive.read_bytes() + f"\r\n--{boundary}--\r\n".encode()
        credentials = os.environ["CENTRAL_USERNAME"] + ":" + os.environ["CENTRAL_PASSWORD"]
        token = base64.b64encode(credentials.encode()).decode()
        request = urllib.request.Request(
            "https://central.sonatype.com/api/v1/publisher/upload?publishingType=AUTOMATIC",
            data=body,
            headers={"Authorization": "Bearer " + token,
                     "Content-Type": "multipart/form-data; boundary=" + boundary},
            method="POST",
        )
        try:
            with urllib.request.urlopen(request, timeout=120) as response:
                deployment = response.read().decode().strip()
        except urllib.error.HTTPError as error:
            raise SystemExit(f"Maven Central upload failed: HTTP {error.code}") from None
        print("Maven Central deployment submitted: " + deployment)


if __name__ == "__main__":
    publish()
