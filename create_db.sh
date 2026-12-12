#!/usr/bin/bash

cat schema.sql | sqlite3 ./points.db
