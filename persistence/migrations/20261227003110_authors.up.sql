-- Add up migration script here
CREATE TABLE "authors"
(
    "id"          uuid          NOT NULL DEFAULT uuidv7(),
    "name"        varchar(255)  NOT NULL,
    "birth_date"  date          NULL,
    "death_date"  date          NULL,
    "biography"   text          NULL,
    "website_url" varchar(2048) NULL,
    "image_key"   varchar(255)  NULL,
    "created_at"  timestamptz   NOT NULL DEFAULT now(),
    "updated_at"  timestamptz   NOT NULL DEFAULT now(),
    CONSTRAINT "authors_pkey" PRIMARY KEY ("id")
);

CREATE INDEX "author_name_idx" ON "authors" ("name");
CREATE INDEX "author_name_like_idx" ON "authors" USING gin ("name" gin_trgm_ops);

CREATE TRIGGER "author_update_at_tgr"
    BEFORE UPDATE
    ON "authors"
    FOR EACH ROW
EXECUTE PROCEDURE moddatetime("updated_at");
