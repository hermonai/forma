"""The client against a real headless FORMA (`FORMA_CLI`, or `forma` on PATH)."""

from __future__ import annotations

import math
import os
import subprocess
import sys
import time
from functools import partial
from io import StringIO
from pathlib import Path
from unittest.mock import Mock

import pytest

import forma as sc
from forma._generated.tools import TOOL_NAMES
from forma._mcp import Client


@pytest.fixture()
def d():
    with sc.headless() as s:
        yield s


def client_process(monkeypatch, response):
    process = Mock(stdin=StringIO(), stdout=StringIO(response + "\n"))
    process.poll.return_value = None
    monkeypatch.setattr(subprocess, "Popen", lambda *args, **kwargs: process)
    return process


def test_client_releases_the_process_when_initialization_fails(monkeypatch):
    process = client_process(monkeypatch, '{"id":1,"error":{"message":"initialization refused"}}')
    with pytest.raises(sc.SolidCraftError, match="initialization refused"):
        Client([], cli="forma")
    assert process.stdin.closed and process.stdout.closed
    process.wait.assert_called_once()


@pytest.mark.parametrize("exit_code", [None, 0])
def test_client_closes_both_pipes_even_if_the_server_already_exited(monkeypatch, exit_code):
    process = client_process(monkeypatch, '{"id":1,"result":{}}')
    client = Client([], cli="forma")
    process.poll.return_value = exit_code
    client.close()
    assert process.stdin.closed and process.stdout.closed
    process.kill.assert_not_called()


def test_client_waits_for_a_server_it_had_to_kill(monkeypatch):
    process = client_process(monkeypatch, '{"id":1,"result":{}}')
    process.wait.side_effect = [subprocess.TimeoutExpired("forma", 10), -1]
    Client([], cli="forma").close()
    process.kill.assert_called_once()
    assert process.wait.call_count == 2
    assert process.stdin.closed and process.stdout.closed


def test_every_mcp_tool_has_a_method():
    """The bindings follow the server: a tool added to MCP without regenerating fails here."""
    c = Client(["--headless"])
    try:
        listed = {t["name"] for t in c.list_tools()}
    finally:
        c.close()
    assert listed == set(TOOL_NAMES), f"regenerate with `cargo xtask python`: {sorted(listed ^ set(TOOL_NAMES))}"
    for name in listed:
        assert callable(getattr(sc.Session, name)), name


def test_box_and_holes_report_their_volume(d):
    d.cmd.solid.box(length=60, width=40, height=8, corner=[0, 0, 0], body_name="Plate")
    for x, y in [(8, 8), (52, 8), (8, 32), (52, 32)]:
        d.cmd.solid.hole(position=(x, y, 8), diameter=6)
    m = d.measure(summary=True)
    assert m["bodies"][0]["volume_mm3"] == pytest.approx(60 * 40 * 8 - 4 * math.pi * 9 * 8, rel=1e-9)
    report = d.changes()
    assert report.startswith("+ Plate: vol 18295.2213  bbox [0, 0, 0]..[60, 40, 8]  faces 10"), report


def test_numpy_values_are_sent_as_numbers(d):
    np = pytest.importorskip("numpy")
    d.cmd.solid.box(length=np.float64(10), width=np.int64(20), height=np.array(30.0), corner=np.zeros(3))
    bb = d.measure(summary=True)["bodies"][0]["bbox"]
    assert bb == {"min": [0.0, 0.0, 0.0], "max": [10.0, 20.0, 30.0]}


@pytest.mark.parametrize("typed", [False, True], ids=["call", "cmd"])
def test_omitted_sheet_settings_are_kept_and_none_clears_them(d, typed):
    d.call("solid.box", length=60, width=40, height=8)
    d.call("drawing.create")
    set_sheet = d.cmd.drawing.sheet.set if typed else partial(d.call, "drawing.sheet.set")
    set_sheet(sheet="Sheet 1", scale="1:2", title_block="built-in")
    set_sheet(sheet="Sheet 1", dpi=600)
    sheet = d.call("drawing.inspect")["sheets"][0]
    assert sheet["scale"] == "1:2" and sheet["title_block"] is not None

    set_sheet(sheet="Sheet 1", scale=None, title_block=None, dpi=None)
    sheet = d.call("drawing.inspect")["sheets"][0]
    assert sheet["scale"] is None and sheet["title_block"] is None
    assert sheet["dpi"] == 600  # dpi does not accept null, so None still omits it.


@pytest.mark.parametrize("typed", [False, True], ids=["call", "cmd"])
def test_required_group_can_be_cleared_with_none(d, typed):
    d.call("parameters.add", name="len", expression="60 mm")
    group = d.call("parameters.group.create", name="Mount")["group"]["id"]
    assign = d.cmd.parameters.group.assign if typed else partial(d.call, "parameters.group.assign")
    assert assign(name="len", group=group)["group"] == group
    assert assign(name="len", group=None)["group"] is None


@pytest.mark.parametrize("typed", [False, True], ids=["call", "cmd"])
def test_nullable_field_in_an_alternative_is_sent_as_null(typed):
    transport = Mock(server_version="")
    transport.call_tool.return_value = ({}, [], [])
    session = sc.Session(transport)
    select = session.cmd.view.render_select if typed else partial(session.call, "view.render_select")
    select(kind="nothing", id=None)
    transport.call_tool.assert_called_once_with("execute", {"command": "view.render_select", "params": {"kind": "nothing", "id": None}})


def test_mistakes_fail_where_they_were_written(d):
    with pytest.raises(TypeError, match="bogus"):
        d.cmd.solid.box(length=1, width=1, height=1, bogus=3)
    with pytest.raises(sc.EncodeError, match="length is nan"):
        d.cmd.solid.box(length=float("nan"), width=1, height=1)
    with pytest.raises(sc.SolidCraftError, match="no_such"):
        d.call("solid.no_such_command")


def test_connect_passes_the_allowed_folders_on(monkeypatch):
    seen = []
    monkeypatch.setattr(sc._session, "Client", lambda args, cli=None: seen.append(args))
    monkeypatch.setattr(sc._session, "Session", lambda client, report=False: None)
    sc.connect("127.0.0.1:1", allow_paths=["/a", "/b"], extra_args=["--compact"])
    assert seen == [["--connect", "127.0.0.1:1", "--allow-path", "/a", "--allow-path", "/b", "--compact"]]


@pytest.mark.parametrize("mode", ["pinned", "package"])
def test_client_headless_and_connect_resolve_pinned_cli(monkeypatch, mode):
    launched = []

    def fake_popen(argv, **kwargs):
        launched.append(argv)
        process = Mock(stdin=StringIO(), stdout=StringIO('{"id":1,"result":{}}\n'))
        process.poll.return_value = None
        return process

    monkeypatch.setattr(subprocess, "Popen", fake_popen)
    monkeypatch.setattr(sc._mcp, "find_cli", lambda pinned=False: "/pinned/forma-cli" if pinned else "/default/forma-cli")
    monkeypatch.setattr(sc._session, "Session", lambda client, report=False: client)

    sc.headless(cli=mode).close()
    sc.connect("127.0.0.1:1", cli=mode).close()
    Client([], cli="./package").close()

    assert launched[0][0] == "/pinned/forma-cli"
    assert launched[1][0] == "/pinned/forma-cli"
    assert launched[2][0] == "./package"


def test_find_cli_pinned_honors_bundled_binary_and_reports_missing_version(tmp_path, monkeypatch):
    monkeypatch.setattr(sc._mcp, "__file__", str(tmp_path / "_mcp.py"))
    monkeypatch.setenv("FORMA_CLI", "/some/override/forma-cli")

    bundled = tmp_path / "bin" / sc._download.EXE
    bundled.parent.mkdir()
    bundled.write_text("bundled")
    assert sc.find_cli(pinned=True) == str(bundled)

    bundled.unlink()
    monkeypatch.setattr(sc._download, "package_version", lambda: "")
    with pytest.raises(sc.FormaError, match="no generated bindings"):
        sc.find_cli(pinned=True)
    monkeypatch.setenv("FORMA_CLI", "package")
    with pytest.raises(sc.FormaError, match="no generated bindings"):
        sc.find_cli()

    monkeypatch.setattr(sc._download, "package_version", lambda: "99.99.99")
    monkeypatch.setattr(sc._download, "cached", lambda version: None)
    monkeypatch.setenv("FORMA_NO_DOWNLOAD", "1")
    with pytest.raises(sc.FormaError, match="99.99.99.*FORMA_NO_DOWNLOAD"):
        sc.find_cli(pinned=True)


def test_describe_gives_a_commands_schemas(d):
    about = d.describe("solid.hole")
    assert about["id"] == "solid.hole" and "input" in about, about


def test_changes_are_relative_to_the_mark(d):
    d.cmd.solid.box(length=10, width=10, height=10, body_name="A")
    d.mark()
    d.cmd.solid.box(length=10, width=10, height=5, corner=[0, 0, 10], operation="join")
    assert d.changes().startswith("~ A: vol 1000 -> 1500"), d.changes()


def test_changes_reports_a_hole_moved_inside_a_body(d):
    d.cmd.solid.box(length=40, width=30, height=10, corner=[0, 0, 0], body_name="Plate")
    d.cmd.solid.hole(position=[10, 10, 10], diameter=5, depth=10, name="H")
    d.mark()
    d.cmd.timeline.edit(feature="H", set={"position": [30, 10, 10]})
    assert "~ Plate" in d.changes() and "centre of mass" in d.changes(), d.changes()


def test_changes_reports_holes_moved_apart_symmetrically(d):
    d.cmd.parameters.change(name="s", expression="20 mm")
    d.cmd.solid.box(length=40, width=30, height=10, corner=[0, 0, 0], body_name="Plate")
    d.cmd.solid.hole(position=["20 mm - s / 2", "15 mm", "10 mm"], diameter=5, depth=10)
    d.cmd.solid.hole(position=["20 mm + s / 2", "15 mm", "10 mm"], diameter=5, depth=10)
    d.mark()
    d.cmd.parameters.change(name="s", expression="26 mm")
    assert "~ Plate" in d.changes() and "inertia changed" in d.changes(), d.changes()
    d.mark()
    d.cmd.parameters.change(name="s", expression="13 mm * 2")
    assert d.changes().startswith("no geometry changed"), d.changes()
    # A mass of its own scales the inertia and moves nothing.
    d.mark()
    d.cmd.body.mass(body="Plate", mass=2.0)
    assert d.changes().startswith("no geometry changed"), d.changes()


def test_changes_compares_centres_of_mass_before_rounding_them():
    def body(x):
        return {"P": {"volume": 1, "bbox": [[0, 0, 0], [1, 1, 1]], "faces": 7, "part": None, "com": [x, 0.0, 0.0]}}

    # The same to four decimals, yet moved; and apart by no more than a rebuild's noise.
    assert "centre of mass" in sc._session._summary(body(500.000384845), body(500.000376991))
    assert sc._session._summary(body(500.0), body(500.0 + 1e-10)).startswith("no geometry changed")


def test_find_lists_ids_with_their_parameters():
    found = sc.find("solid.box")
    assert found.splitlines()[0].startswith("solid.box (Box): length, width, height")
    assert sc.find("no-such-word-anywhere") == "no command matches 'no-such-word-anywhere'"


def test_the_daemon_keeps_one_design_across_scripts(tmp_path: Path):
    env = {**os.environ, "FORMA_SESSION": str(tmp_path / "session.json"), "FORMA_REPORT": "1"}
    serve = subprocess.Popen([sys.executable, "-m", "forma", "serve", "--allow-path", str(tmp_path)], env=env, cwd=tmp_path)
    try:
        for _ in range(200):
            if (tmp_path / "session.json").exists():
                break
            time.sleep(0.05)
        first = "import forma as sc\nd = sc.session()\nd.cmd.solid.box(length=10, width=10, height=10, body_name='A')\n"
        out1 = subprocess.run([sys.executable, "-c", first], env=env, cwd=tmp_path, capture_output=True, text=True, check=True).stdout
        assert "[FORMA] + A: vol 1000" in out1, out1
        second = "import forma as sc\nd = sc.session()\nprint(sorted(b['name'] for b in d.measure(summary=True)['bodies']))\n"
        out2 = subprocess.run([sys.executable, "-c", second], env=env, cwd=tmp_path, capture_output=True, text=True, check=True).stdout
        assert "['A']" in out2 and "no geometry changed" in out2, out2
    finally:
        subprocess.run([sys.executable, "-m", "forma", "stop"], env=env, cwd=tmp_path, check=False)
        serve.wait(timeout=30)


def test_engineering_limits_and_error_compatibility(d):
    d.cmd.solid.box(length=10, width=20, height=30)
    passed = d.check_requirements(requirements={"volume_mm3": {"min": 5999, "max": 6001}})
    failed = d.check_requirements(requirements={"volume_mm3": {"max": 5900}})
    assert passed["status"] == "pass"
    assert failed["status"] == "fail"
    assert failed["checks"][0]["margin"] == pytest.approx(-100)
    assert (passed["document_id"], passed["revision"]) == (failed["document_id"], failed["revision"])
    assert sc.FormaError is sc.SolidCraftError
    with pytest.raises(sc.FormaError):
        d.check_requirements(requirements={"mass_g": {"min": 3, "max": 1}})


def test_body_and_material_evidence_with_a_keep_out(d):
    d.cmd.solid.box(length=10, width=20, height=30, body_name="Plate")
    d.cmd.material.assign(bodies=["Plate"], material="Aluminum")
    limits = {
        "bodies": [{"name": "Plate", "material": "Aluminum", "mass_g": {"max": 17}}],
        "keep_out": [{"name": "cable", "min_mm": [12, 0, 0], "max_mm": [15, 1, 1]}],
    }
    passed = d.check_requirements(requirements=limits)
    assert passed["status"] == "pass"
    assert passed["bodies"][0]["checks"][0]["margin"] > 0
    limits["bodies"][0]["material"] = "Steel"
    failed = d.check_requirements(requirements=limits)
    assert failed["status"] == "fail"
    assert failed["bodies"][0]["material"]["observed"] == "Aluminum"
    assert failed["revision"] == passed["revision"]
