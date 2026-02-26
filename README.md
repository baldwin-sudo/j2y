## Json grammar:
```bash
value = object | array | string | number | true | false | null

object = "{" (string ":" value ("," string ":" value)*)? "}"

array = "[" (value ("," value)*)? "]"
```
### Parser implementations :
 - since there is no operator precendence , a recursive parser is enough .
 1. parse a {
 2. parsw a value 
 2. if { parse a json object .
 3. if [ parse an array .
 4. else parse a primitive ( string number null ,treu false ) 
### Future :
-- fix typos
-- handle errors gracefully
