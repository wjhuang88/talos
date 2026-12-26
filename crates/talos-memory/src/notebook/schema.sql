CREATE TABLE consent(singleton INTEGER PRIMARY KEY CHECK(singleton=1), epoch TEXT, profile TEXT NOT NULL) STRICT;
INSERT INTO consent VALUES(1,NULL,hex(randomblob(16)));
CREATE TABLE pages(
    book TEXT NOT NULL, id TEXT NOT NULL PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL,
    revision INTEGER NOT NULL CHECK(revision>0), created TEXT NOT NULL, updated TEXT NOT NULL,
    source TEXT NOT NULL
) STRICT;
CREATE INDEX directory ON pages(book,id);
CREATE TABLE requests(book TEXT NOT NULL, request TEXT NOT NULL, PRIMARY KEY(book,request)) STRICT;
CREATE TABLE retired(book TEXT PRIMARY KEY CHECK(book<>'')) STRICT;
