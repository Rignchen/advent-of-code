create aggregate product(numeric) (
  sfunc = numeric_mul,
  stype = numeric,
  initcond = '1'
);

create temporary table things (id int not null);
-- insert into things values (<insert values here>);
select id from things group by id order by count(id) asc limit 3;
