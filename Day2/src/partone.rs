fn main() {
    //let stuff: Vec<char> = "roygbv".chars().collect();
    let stuff: Vec<char> = "ryyrvrbobvovorobrvvobbororboyvvrbobroboborovboryroyorrooorbborboboyooovrrorovrvbrrryooooorrbrorrrybyrrvyrbborooroooryboyvvybybrbrovyrrrobbrbyybrrvrrryovrovyyvyrrborobrvrobryyrborvovrrrroorrrvryryrryyovbvyboybvoorrbybbrvrbvooyoybborbybvboooorvoyrybrbbrrbbryobrrbrrbrrrooyrrrovvrbrrrbrobrobboyrrrbrororbvrrybvoyovyvbbbrooyvbrrooboobrbrbrborrrryrvborboororryvbrrbrrrbbyobbrryoovbbbyoobbryboobrrrborbbrorvyybvborvoorobrbyrrvbyorybbvbyobboryoorrbvorvbbbyvoryorybrbroobrorryyyroorbovbybrrbrrobbbbvorovryrovbrrrrybrorbryboorvboyrvoorrrbrbvovbbvrvrororobbbrrvroooyobvooyvrbrroyrrroryvrbboyrrvorooorybbyvorrorobbrorbborrbbbbvovryvbvbvvooybbboyyrbrvyvrroobobroyoorroyroovoobborrobyroobrboroooovoobbbvrorrrovrbrybbvbyobyrbbybrbyoroyobbbrvrvyrrobyoobrorvyoroborrorroryoyboyvooobbobyvvbyrbrrbbbrroroyrorbvororrooybobroobrrbbrrorbrboobrbobbrboyvvboooryrorvrvrbrbovrrrrbvrorrooroobyoobbyboryrvryrbbrorybyoooorbrrbobbyooryborybvbybrovobroyyovvvrvoyrovryvroybrvvyroyboooybooyorrorbrobobvoyoobyryyryvoobovbyybovybovoryrorrvrorrybyybrrboo".chars().collect();
    let mut stuffPos = 0;
    let order: Vec<char> = "roygbv".chars().collect();
    let mut pos  = 0;
    let mut distance: u32 = 0;
    //let mut t;
    //let mut tDist;

    for letter in 0..stuff.len() {
        let mut i = 1;
        while order[(pos + i) % 6] != stuff[letter] {
            i += 1;
            //for char in &order {
            //    if *char == stuff[letter] {
            //        t = true;
            //        distance += tDist + 1;
            //        println!("letter {} pos {} distance {}", stuff[letter], pos, distance);
            //    } else {
            //        tDist += 1;
            //    }
            //    pos += 1;
            //}
            //pos = 0;
        }
        distance += i as u32;
        pos = pos + i;
        pos = pos % 6;
    }
    println!("{}", distance);
}


