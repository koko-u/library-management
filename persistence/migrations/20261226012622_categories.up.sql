-- Add up migration script here
CREATE TABLE "categories"
(
    "id"         uuid        NOT NULL DEFAULT uuidv7(),
    "name"       citext      NOT NULL,
    "created_at" timestamptz NOT NULL DEFAULT now(),
    "updated_at" timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT "categories_pkey" PRIMARY KEY ("id"),
    CONSTRAINT "category_name_unique" UNIQUE ("name"),
    CONSTRAINT "category_name_length_255_check" CHECK ( char_length("name") <= 255 )
);

CREATE TRIGGER "category_update_at_tgr"
    BEFORE UPDATE
    ON "categories"
    FOR EACH ROW
EXECUTE PROCEDURE moddatetime("updated_at");
