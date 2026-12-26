"""Pure public data regression cases, executed in the repository CI."""

import copy
from pathlib import Path
import tempfile
import unittest

from contract import read_document, validate_pair
from check_credentials import QUERY_SECRET, PATH_SECRET, PRIVATE_PATH_SECRET, PRIVATE_DATA, REAL_TOKEN, METADATA_HEADER, METADATA_SECRET
from check_sdk_contract import wire_kind
from check_version import check as check_version


def fixture():
    schemas = {
        "Capabilities": {"properties": {"features": {"properties": {"playback_ticket_header": {"const": True}, "credentials_in_urls": {"const": False}}}}},
        "StreamTicket": {"required": ["stream_url", "expires_at"], "properties": {"stream_path": {"type": "string"}, "ticket": {"type": "string"}, "expires_at": {"type": "string"}, "header_name": {"const": "X-SXAPI-Stream-Ticket"}}},
        "SubtitleTicket": {"properties": {"header_name": {"const": "X-SXAPI-Subtitle-Ticket"}}},
    }
    paths = {name: {"get": {"operationId": name[1:], "responses": {}}} for name in ["/capabilities", "/sessions", "/libraries", "/media", "/playback/sessions"]}
    paths["/capabilities"]["get"]["responses"] = {"200": {"description": "fixture", "content": {"application/json": {"schema": {"oneOf": [{"$ref": "#/components/schemas/" + name} for name in schemas]}}}}}
    return {"openapi": "3.1.0", "info": {"version": "1.0.0"}, "servers": [{"url": "/sxapi/v1"}], "paths": paths, "components": {"schemas": schemas}}


class ContractChecks(unittest.TestCase):
    def test_same_generated_pair(self):
        doc = fixture()
        validate_pair(doc, copy.deepcopy(doc))

    def test_operation_drift_rejected(self):
        doc = fixture()
        client = copy.deepcopy(doc)
        client["paths"]["/media"]["get"]["summary"] = "drift"
        with self.assertRaises(ValueError):
            validate_pair(doc, client)

    def test_old_header_contract_rejected(self):
        doc = fixture()
        del doc["components"]["schemas"]["Capabilities"]["properties"]["features"]["properties"]["playback_ticket_header"]
        with self.assertRaises(ValueError):
            validate_pair(doc, doc)

    def test_duplicate_json_rejected(self):
        with self.assertRaises(ValueError):
            read_document(b'{"openapi":"3.1.0","openapi":"3.1.0"}')

    def test_query_security_rejected(self):
        doc = fixture()
        doc["components"]["securitySchemes"] = {"bad": {"type": "apiKey", "in": "query"}}
        with self.assertRaises(ValueError):
            validate_pair(doc, doc)

    def test_player_roots_accepted_and_admin_root_rejected(self):
        doc = fixture()
        for path in ["/persons", "/episodes", "/folders", "/prefetch/grants", "/events", "/subtitle-downloads/{id}", "/iptv/channels/{id}"]:
            doc["paths"][path] = {"get": {"operationId": path[1:], "responses": {}}}
        validate_pair(doc, copy.deepcopy(doc))
        doc["paths"]["/admin"] = {"get": {"operationId": "admin", "responses": {}}}
        with self.assertRaises(ValueError):
            validate_pair(doc, copy.deepcopy(doc))

    def test_home_directory_rejected_but_path_template_accepted(self):
        # Built from parts so this file does not trip the credential scan itself.
        for line in ["/Users/" + "fixture/project/spec.json", "see /" + "root/build", "/opt/" + "github-runners/one"]:
            self.assertIsNotNone(PRIVATE_DATA.search(line))
        self.assertIsNone(PRIVATE_DATA.search("ECAL serves it as /Users/{Id}/Images/Primary"))

    def test_unused_schema_rejected(self):
        doc = fixture()
        doc["components"]["schemas"]["Unneeded"] = {"type": "string"}
        with self.assertRaises(ValueError):
            validate_pair(doc, doc)

    def test_bad_url_credentials_detected_without_secret_literals(self):
        for key in ["ticket", "token", "api_key", "access_token", "refresh_token", "X-Emby-Token"]:
            self.assertIsNotNone(QUERY_SECRET.search("https://streamix.example/read?" + key + "=fixture"))
        self.assertIsNotNone(PATH_SECRET.search("/" + "stx_sxplay_" + "fixture"))
        self.assertIsNotNone(PRIVATE_PATH_SECRET.search("/nimbus-play/v1/sxapi/" + "a" * 64))
        self.assertIsNotNone(REAL_TOKEN.search("stx_sx_" + "a" * 64))
        # Rotating login refresh tokens (server 0.9.0-rc.27) are credentials too.
        self.assertIsNotNone(REAL_TOKEN.search("stx_sxls_" + "a" * 64))
        self.assertIsNotNone(PATH_SECRET.search("/" + "stx_sxls_" + "fixture"))
        # Legacy personal credentials are accepted by POST /sessions/refresh (server 0.9.0-rc.32).
        self.assertIsNotNone(REAL_TOKEN.search("stx_rt_" + "a" * 64))
        self.assertIsNotNone(PATH_SECRET.search("/" + "stx_rt_" + "fixture"))
        # Folder-disc member tickets (server 0.9.0-rc.28) are credentials too.
        self.assertIsNotNone(REAL_TOKEN.search("stx_sxdisc_" + "a" * 64))
        self.assertIsNotNone(PATH_SECRET.search("/" + "stx_sxdisc_" + "fixture"))
        # External player link tickets (server 0.9.0-rc.30) sit in a URL path by design; never publish one.
        self.assertIsNotNone(REAL_TOKEN.search("stx_sxext_" + "a" * 64))
        self.assertIsNotNone(PATH_SECRET.search("/sxapi/v1/external/" + "stx_sxext_" + "a" * 64 + "/fixture.mkv"))
        # The published pattern of IssuedExternalLink.stream_path is a template, not a ticket.
        self.assertIsNone(PATH_SECRET.search("^/sxapi/v1/external/stx_sxext_[0-9a-f]{64}/[^/]+$"))
        self.assertIsNone(QUERY_SECRET.search("/media?cursor=opaque&limit=20"))

    def test_header_label_privacy_rule(self):
        bad = "X-Streamix-Device-Name: " + "https://streamix.example"
        self.assertIsNotNone(METADATA_HEADER.search(bad))
        self.assertIsNotNone(METADATA_SECRET.search(bad))
        self.assertIsNone(METADATA_SECRET.search("X-Streamix-Client: ExamplePlayer/1.0.0"))

    def test_wire_kind_preserves_nullable_numeric_and_refs(self):
        self.assertEqual(wire_kind({"anyOf": [{"type": "integer", "format": "int64"}, {"type": "null"}]}), "integer:int64|null")
        self.assertEqual(wire_kind({"$ref": "#/components/schemas/User"}), "ref:User")
        self.assertEqual(wire_kind({"type": "array", "maxItems": 50, "items": {"type": "object"}}), "array:object")


def release_files(directory, version="1.2.3-rc.4", build="20261203.001", kit_build=None, cargo=None, locked=None, changelog=None):
    """Write the version records of a minimal fictional repository."""
    root = Path(directory)
    (root / "spec").mkdir()
    files = {
        "VERSION": version + "\n",
        "BUILD": build + "\n",
        "spec/SOURCE.json": '{"kit_build": "%s"}\n' % (kit_build or build),
        "Cargo.toml": '[workspace.package]\nversion = "%s"\n' % (cargo or version),
        "Cargo.lock": "".join('[[package]]\nname = "%s"\nversion = "%s"\n\n' % (name, locked or version)
                              for name in ["streamix-kit", "streamix-kit-example", "serde"]),
        "CHANGELOG.md": changelog if changelog is not None else
            "# Changelog\n\n## %s - 2026-12-03\n\n- Build %s.\n\n## 1.2.3-rc.3\n\n- Build 20261201.025.\n" % (version, build),
    }
    for name, text in files.items():
        (root / name).write_bytes(text.encode())
    return root


class VersionChecks(unittest.TestCase):
    def test_consistent_records_accepted(self):
        with tempfile.TemporaryDirectory() as directory:
            self.assertEqual(check_version(release_files(directory)), ("1.2.3-rc.4", "20261203.001"))

    def test_each_disagreement_rejected(self):
        for change in [{"kit_build": "20261203.002"}, {"cargo": "1.2.3-rc.3"}, {"locked": "1.2.3-rc.3"},
                       {"build": "20261203.000"}, {"build": "20261302.001"}, {"build": "2026120.001"}, {"version": "1.2"},
                       {"changelog": "# Changelog\n\n## 1.2.3-rc.4\n\n- Build 20261201.025.\n"},
                       {"changelog": "# Changelog\n\n## 1.2.3-rc.40\n\n- Build 20261203.001.\n"},
                       {"changelog": "# Changelog\n\n## 1.2.3-rc.4\n\n- Build 20261201.025.\n\n## 1.2.3-rc.3\n\n- Build 20261203.001.\n"}]:
            with self.subTest(change=change), tempfile.TemporaryDirectory() as directory:
                with self.assertRaises(ValueError):
                    check_version(release_files(directory, **change))


if __name__ == "__main__":
    unittest.main()
