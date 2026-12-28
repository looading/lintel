"""lintel-observe 的可选接收端适配器。在 create_app 后安装，以复用现有鉴权和 HTTPS 网关。"""

import hashlib
import hmac
import json
import sqlite3
import uuid

from flask import abort, jsonify, request


def install(app, database):
    """database() 提供与 observe.db 相同的写事务；提交完成后才向 uploader 发回执。"""
    ingest_dump = app.view_functions["ingest"]
    with database() as conn:
        conn.execute("""CREATE TABLE IF NOT EXISTS lintel_text_reports(
            app TEXT NOT NULL, rid TEXT NOT NULL, digest TEXT NOT NULL, receipt TEXT NOT NULL,
            kind TEXT NOT NULL, envelope TEXT NOT NULL, PRIMARY KEY(app,rid))""")
        conn.execute("""CREATE TABLE IF NOT EXISTS lintel_host_sessions(
            app TEXT NOT NULL, sid TEXT NOT NULL, started INTEGER, crashed INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY(app,sid))""")
        conn.execute("""CREATE TRIGGER IF NOT EXISTS lintel_dump_id_guard BEFORE INSERT ON reports
            WHEN EXISTS(SELECT 1 FROM lintel_text_reports WHERE app=NEW.app AND rid=NEW.rid)
            BEGIN SELECT RAISE(ABORT,'lintel_event_id_conflict'); END""")

    def canonical_id(value):
        try:
            if not isinstance(value, str) or str(uuid.UUID(value)) != value:
                raise ValueError
        except ValueError:
            abort(400, "需要规范 UUID")
        return value

    def receive():
        if request.mimetype != "application/json":
            # 复用原接收器的内容冲突、完整性校验和去重；只有已持久保存的报告才作为崩溃证据。
            try:
                response = app.make_response(ingest_dump())
            except sqlite3.IntegrityError as error:
                if str(error) == "lintel_event_id_conflict":
                    abort(409, "报告 ID 已用于文本事件")
                raise
            if 200 <= response.status_code < 300:
                m = json.loads(request.form["metadata"])
                if (m.get("kind") == "fatal" and m.get("source_id") == "native-host"
                        and m.get("source", {}).get("backend") == "native" and m.get("session_id")):
                    # 旧接收器不校验扩展字段；已持久接收的 dump 不因可选关联字段无效而丢回执。
                    try:
                        sid = str(uuid.UUID(str(m["session_id"])))
                    except ValueError:
                        return response
                    with database() as conn:
                        conn.execute("""INSERT INTO lintel_host_sessions(app,sid,crashed) VALUES(?,?,1)
                            ON CONFLICT(app,sid) DO UPDATE SET crashed=1""", (m["application_id"], sid))
            return response

        request.max_content_length = 80 * 1024
        raw = request.get_data()
        data = request.get_json()
        if not isinstance(data, dict) or type(data.get("schema_version")) is not int or data["schema_version"] != 1:
            abort(400, "不支持的事件版本")
        m, event = data.get("metadata"), data.get("event")
        if not isinstance(m, dict) or type(m.get("schema_version")) is not int or m["schema_version"] != 1 or not isinstance(event, dict):
            abort(400, "缺少 metadata 或 event")
        aid, rid, kind = m.get("application_id"), canonical_id(m.get("report_id")), m.get("kind")
        if not isinstance(aid, str) or not 1 <= len(aid.encode()) <= 253 or not aid.isprintable():
            abort(400, "无效的应用 ID")
        if kind not in ("rust_panic", "javascript_error", "session"):
            abort(400, "无效的事件类型")
        key = hashlib.sha256((aid + "\0" + rid).encode()).hexdigest()
        if not hmac.compare_digest(request.headers.get("Idempotency-Key", "").encode(), key.encode()):
            abort(400, "幂等键不匹配")
        if kind == "session":
            sid = canonical_id(m.get("session_id"))
            started = event.get("started_at_unix_ms")
            if (type(started) is not int or not 0 < started < 253402300800000
                    or event.get("phase") not in ("started", "clean", "returned_error", "unwound")):
                abort(400, "无效的会话事件")
        digest = hashlib.sha256(raw).hexdigest()
        with database() as conn:
            if conn.execute("SELECT 1 FROM reports WHERE app=? AND rid=?", (aid, rid)).fetchone():
                abort(409, "报告 ID 已用于 minidump")
            old = conn.execute("SELECT digest,receipt FROM lintel_text_reports WHERE app=? AND rid=?", (aid, rid)).fetchone()
            if old:
                if old[0] != digest:
                    abort(409, "同一报告 ID 对应不同内容")
                receipt, status = old[1], 200
            else:
                receipt, status = uuid.uuid4().hex, 201
                conn.execute("INSERT INTO lintel_text_reports VALUES(?,?,?,?,?,?)",
                             (aid, rid, digest, receipt, kind, raw.decode("utf-8")))
                if kind == "session":
                    conn.execute("""INSERT INTO lintel_host_sessions(app,sid,started) VALUES(?,?,?)
                        ON CONFLICT(app,sid) DO UPDATE SET started=coalesce(lintel_host_sessions.started,excluded.started)""",
                                 (aid, sid, started))
        return jsonify(schema_version=1, report_id=rid, receipt_id=receipt), status

    app.view_functions["ingest"] = receive
