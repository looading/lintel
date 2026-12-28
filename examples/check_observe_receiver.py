"""用实际 lintel-observe 应用和临时数据库验证协议，无需运行网络服务。"""
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import sys
import tempfile
import uuid

from lintel_observe_receiver import install


def check(platform):
    sys.path.insert(0, str(platform))
    from observatory.store import Settings, db
    from observatory.web import create_app
    from unittest.mock import patch
    spec = importlib.util.spec_from_file_location("observe_fixture", platform / "examples" / "demo.py")
    fixture = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(fixture)
    with tempfile.TemporaryDirectory() as root, patch.dict(os.environ, {
            "OBS_INGEST_TOKEN": "i" * 32, "OBS_ADMIN_TOKEN": "a" * 32}):
        cfg = Settings(data=root)
        app = create_app(cfg)
        install(app, lambda: db(cfg, True))
        client = app.test_client()
        sid = str(uuid.uuid4())
        def meta(kind, source):
            return dict(schema_version=1, application_id="dev.test", report_id=str(uuid.uuid4()),
                        session_id=sid, kind=kind, source_id=source, source={"backend":"native"})
        def headers(m):
            key = hashlib.sha256(("dev.test\0" + m["report_id"]).encode()).hexdigest()
            return {"Authorization": "Bearer " + cfg.ingest, "Idempotency-Key": key}
        def post_event(m, event, **kwargs):
            return client.post("/v1/crashes", json={"schema_version":1,"metadata":m,"event":event},
                               headers=kwargs.get("headers", headers(m)))
        def post_dump(m):
            return client.post("/v1/crashes", data={"metadata":json.dumps(m),
                               "dump":(io.BytesIO(fixture.dump()), "report.dmp")}, headers=headers(m))
        m = meta("fatal", "native-host")
        assert post_dump(m).status_code == 201
        assert post_dump(m).status_code == 200
        p = meta("rust_panic", "rust-panic")
        assert post_event(p, {"message":"caught"}, headers={}).status_code == 401
        first = post_event(p, {"message":"caught"})
        assert first.status_code == 201 and first.json["report_id"] == p["report_id"]
        again = post_event(p, {"message":"caught"})
        assert again.status_code == 200 and again.json == first.json
        assert post_event(p, {"message":"changed"}).status_code == 409
        cross = dict(m, report_id=p["report_id"])
        assert post_dump(cross).status_code == 409
        assert post_event(dict(p, report_id=m["report_id"]), {"message":"collision"}).status_code == 409
        s = meta("session", "host-session")
        assert post_event(s, {"phase":"started","started_at_unix_ms":1700000000000}).status_code == 201
        js = meta("javascript_error", "webview-js")
        js["source"]["backend"] = "cef"
        assert post_event(js, {"kind":"unhandled_rejection","message":"oops","line":None,"column":None}).status_code == 201
        with db(cfg) as c:
            assert tuple(c.execute("SELECT count(started),sum(crashed) FROM lintel_host_sessions").fetchone()) == (1,1)
            assert c.execute("SELECT count(*) FROM lintel_text_reports").fetchone()[0] == 3
            assert c.execute("SELECT count(*) FROM reports").fetchone()[0] == 1
    print("接收端联调通过：鉴权、两种载荷、冲突回执、重试去重和乱序会话")


if __name__ == "__main__":
    check(Path(sys.argv[1]).resolve())
