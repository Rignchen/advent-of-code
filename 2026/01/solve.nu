#!/usr/bin/env nu

def main [ file:string, --reverse (-r) ] {
  open --raw $file
  | lines
  | each { into int }
  | group-by --to-table
  | update items { length }
  | sort-by items --reverse=$reverse
  | first 3
  | get group
  | math product
}
