CREATE TABLE consent(
    singleton INTEGER PRIMARY KEY CHECK(singleton=1), epoch TEXT, profile TEXT NOT NULL,
    classified INTEGER NOT NULL CHECK(classified IN (0,1) AND (classified=1 OR epoch IS NULL))
) STRICT;
INSERT INTO consent VALUES(1,NULL,hex(randomblob(16)),0);
CREATE TABLE pages(
    book TEXT NOT NULL, id TEXT NOT NULL PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL,
    revision INTEGER NOT NULL CHECK(revision>0), created TEXT NOT NULL, updated TEXT NOT NULL,
    source TEXT NOT NULL
) STRICT;
CREATE INDEX directory ON pages(book,id);
CREATE TABLE requests(book TEXT NOT NULL, request TEXT NOT NULL, PRIMARY KEY(book,request)) STRICT;
CREATE TABLE retired(book TEXT PRIMARY KEY CHECK(book<>'')) STRICT;
CREATE TABLE legacy(
    origin TEXT PRIMARY KEY, fingerprint TEXT, page TEXT UNIQUE,
    state TEXT NOT NULL CHECK(state IN ('pending','excluded','imported','forgotten'))
) STRICT;
CREATE TRIGGER forget_on_delete AFTER DELETE ON pages
BEGIN
  UPDATE legacy SET state='forgotten',fingerprint=NULL,page=NULL WHERE page=old.id;
END;
CREATE TRIGGER forget_on_update AFTER UPDATE OF body,title ON pages
BEGIN
  UPDATE legacy SET state='forgotten',fingerprint=NULL,page=NULL WHERE page=old.id;
END;
