#!/usr/bin/env bash

# Open the URL Quarto prints to preview the slides.
exec quarto preview rust-good-bad-ugly.qmd --render revealjs --no-browser
