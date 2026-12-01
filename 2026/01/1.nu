#!/usr/bin/env nu

def main [ file:string ] {
  open --raw $file
  | lines
  | each { into int }
  | group-by --to-table
  | update items { length }
  | sort-by items -r
  | first 3
  | get group
  | math product
}
