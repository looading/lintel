PRAGMA journal_mode=WAL;
CREATE TABLE IF NOT EXISTS blobs(sha TEXT PRIMARY KEY, data BLOB NOT NULL);
CREATE TABLE IF NOT EXISTS reports(
  receipt TEXT PRIMARY KEY, idem TEXT NOT NULL UNIQUE, app TEXT NOT NULL, rid TEXT NOT NULL,
  meta_sha TEXT NOT NULL, dump_sha TEXT NOT NULL REFERENCES blobs(sha), meta TEXT NOT NULL,
  received INTEGER NOT NULL, at INTEGER NOT NULL, kind TEXT NOT NULL, backend TEXT NOT NULL,
  version TEXT NOT NULL, platform TEXT NOT NULL, model TEXT NOT NULL, arch TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'queued', generation INTEGER NOT NULL DEFAULT 0,
  fp TEXT, title TEXT, reason TEXT, stack TEXT, error TEXT, UNIQUE(app,rid));
CREATE INDEX IF NOT EXISTS report_time ON reports(at,app);
CREATE INDEX IF NOT EXISTS report_queue ON reports(status,received);
CREATE INDEX IF NOT EXISTS report_blob ON reports(dump_sha);
CREATE INDEX IF NOT EXISTS report_group ON reports(fp,at);
CREATE TABLE IF NOT EXISTS symbols(
  app TEXT NOT NULL, debug_id TEXT NOT NULL, name TEXT NOT NULL, format TEXT NOT NULL,
  arch TEXT NOT NULL, bundle TEXT NOT NULL, sha TEXT NOT NULL, size INTEGER NOT NULL,
  created INTEGER NOT NULL, PRIMARY KEY(app,debug_id));
CREATE TABLE IF NOT EXISTS sessions(
  app TEXT NOT NULL, day TEXT NOT NULL, sessions INTEGER NOT NULL, crashed INTEGER NOT NULL,
  PRIMARY KEY(app,day));
CREATE TABLE IF NOT EXISTS alerts(
  id INTEGER PRIMARY KEY, app TEXT NOT NULL, rule TEXT NOT NULL,
  opened INTEGER NOT NULL, updated INTEGER NOT NULL, closed INTEGER, value REAL NOT NULL);
CREATE UNIQUE INDEX IF NOT EXISTS one_open ON alerts(app,rule) WHERE closed IS NULL;
CREATE TABLE IF NOT EXISTS lintel_text_reports(
 app TEXT NOT NULL,rid TEXT NOT NULL,digest TEXT NOT NULL,receipt TEXT NOT NULL,kind TEXT NOT NULL,envelope TEXT NOT NULL,PRIMARY KEY(app,rid));
CREATE UNIQUE INDEX IF NOT EXISTS text_receipt ON lintel_text_reports(receipt);
CREATE TABLE IF NOT EXISTS lintel_host_sessions(app TEXT NOT NULL,sid TEXT NOT NULL,started INTEGER,crashed INTEGER NOT NULL DEFAULT 0,PRIMARY KEY(app,sid));
-- 同日已有完整的业务遥测时，不再叠加该应用的宿主会话事件。
CREATE VIEW IF NOT EXISTS observe_cohorts AS
 SELECT app,day,sessions,crashed FROM sessions
 UNION ALL SELECT h.app,date(h.started/1000,'unixepoch'),count(*),sum(h.crashed)
 FROM lintel_host_sessions h WHERE h.started IS NOT NULL AND NOT EXISTS
 (SELECT 1 FROM sessions s WHERE s.app=h.app AND s.day=date(h.started/1000,'unixepoch'))
 GROUP BY h.app,date(h.started/1000,'unixepoch');
