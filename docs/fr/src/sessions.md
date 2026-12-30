# Sessions et programmes

## L’invite

Chaque ligne tapée est soit :

- **une ligne de programme** : elle commence par une étiquette, un nombre
  entier de 1 à 99999, suivie d’une espace et d’une instruction. Elle est
  enregistrée, pas exécutée. Une ligne de même étiquette remplace la
  précédente. L’interpréteur répond `ok`.

  ```
  ? 10 affiche "a"
  ok
  ```

- **une ligne directe** : une instruction ou une commande, exécutée tout de
  suite.

Les commandes (`lance`, `liste`, `efface`, `charge`, `sauve`, `defs`,
`debut`, `fin`) ne se tapent qu’à l’invite ; une ligne de programme contient
une instruction.

## Retours de l’interpréteur

- `ok` quand une ligne de programme est enregistrée, et après une instruction
  ou une commande directe qui n’affiche rien d’elle-même (`var`, `entre`,
  `vaen`, `si`, `procedure`, `retour`, `stop`, `efface`, `debut`, `charge`,
  `sauve`).
- Pas de `ok` après `affiche`, `lance`, `liste` et `defs`, qui affichent
  quelque chose à la place. Un `affiche` direct avec une expression, et un
  `lance`, se terminent par un saut de ligne.
- Les erreurs s’affichent sur la sortie d’erreur sous la forme
  `nok : <message>`, et rien n’est modifié. Voir
  [Messages d’erreur](errors.md).

```
? var $x = 1 / 0
nok : division par 0
```

## Exécuter un programme

`lance` exécute le programme depuis sa première ligne (ou `lance 100` depuis
la première ligne d’étiquette supérieure ou égale à 100). Les lignes
s’exécutent dans l’ordre des étiquettes, jusqu’à ce que :

- la dernière ligne ait été exécutée ;
- un `stop` s’exécute ;
- une instruction échoue : son erreur est affichée et l’exécution s’arrête.

Les variables sont partagées entre l’invite et le programme, et sont
conservées après une exécution.

```
? var $i = 0
ok
? 10 var $i = $i + 1
ok
? 20 si $i < 3 vaen 10
ok
? lance

? affiche $i
3
```

## Sauts tapés à l’invite

`vaen` et `si … vaen` tapés à l’invite exécutent le programme depuis leur
cible, puis affichent `ok`. `procedure` et `retour` tapés à l’invite ne
modifient que la pile des étiquettes de retour, qu’une exécution ultérieure
utilisera.

## L’étiquette 99999

Une ligne d’étiquette 99999 est enregistrée mais ne s’exécute jamais :
l’exécution s’arrête en l’atteignant. `liste` refuse de lister un programme
qui la contient, et `efface` la supprime puis signale une erreur. C’est un
bogue de l’original, conservé volontairement.
