// Our windows' words in the game's language: tr("{0} left.", name). make-flash.py puts the movie's rows of
// crates/yo3-proto/src/words.txt in place of the #words line, a row for each tr("...") in the script, so a key is always
// written out there. _root.yo3Lang is the game's number for its language (the DLL sets it before the movie loads):
// Japanese, English, German, French, Italian, Spanish, Korean.
var yo3Words = {};
#words
function tr(key) {
    var row = yo3Words[key];
    var text = row[_root.yo3Lang];
    if (text == undefined) {
        text = row[1];
    }
    var out = "";
    var from = 0;
    var at = text.indexOf("{");
    while (at >= 0) {
        out += text.substring(from, at) + arguments[Number(text.charAt(at + 1)) + 1];
        from = at + 3;
        at = text.indexOf("{", from);
    }
    return out + text.substring(from, text.length);
}
