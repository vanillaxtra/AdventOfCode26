fn main() {
    //let stuff: Vec<char> = "roygbv".chars().collect();
    let stuff: Vec<char> = "ryyrvrbobvovorobrvvobbororboyvvrbobroboborovboryroyorrooorbborboboyooovrrorovrvbrrryooooorrbrorrrybyrrvyrbborooroooryboyvvybybrbrovyrrrobbrbyybrrvrrryovrovyyvyrrborobrvrobryyrborvovrrrroorrrvryryrryyovbvyboybvoorrbybbrvrbvooyoybborbybvboooorvoyrybrbbrrbbryobrrbrrbrrrooyrrrovvrbrrrbrobrobboyrrrbrororbvrrybvoyovyvbbbrooyvbrrooboobrbrbrborrrryrvborboororryvbrrbrrrbbyobbrryoovbbbyoobbryboobrrrborbbrorvyybvborvoorobrbyrrvbyorybbvbyobboryoorrbvorvbbbyvoryorybrbroobrorryyyroorbovbybrrbrrobbbbvorovryrovbrrrrybrorbryboorvboyrvoorrrbrbvovbbvrvrororobbbrrvroooyobvooyvrbrroyrrroryvrbboyrrvorooorybbyvorrorobbrorbborrbbbbvovryvbvbvvooybbboyyrbrvyvrroobobroyoorroyroovoobborrobyroobrboroooovoobbbvrorrrovrbrybbvbyobyrbbybrbyoroyobbbrvrvyrrobyoobrorvyoroborrorroryoyboyvooobbobyvvbyrbrrbbbrroroyrorbvororrooybobroobrrbbrrorbrboobrbobbrboyvvboooryrorvrvrbrbovrrrrbvrorrooroobyoobbyboryrvryrbbrorybyoooorbrrbobbyooryborybvbybrovobroyyovvvrvoyrovryvroybrvvyroyboooybooyorrorbrobobvoyoobyryyryvoobovbyybovybovoryrorrvrorrybyybrrboo".chars().collect();
    let mut stuffPos = 0;
    let order: Vec<char> = "roygbv".chars().collect();
    


    let mut t = vec![0; 6];

    for k in &stuff {
        for j in 0..6 {
            if order[j] == *k {
                t[j] += 1;
            }
        }
    }

    let mut pos: u32  = 0;
    let mut distance: u32 = 0;

    //let mut tDist;

    for idk in 0..stuff.len() {
        let mut dist = 0;
        let mut color: u32 = 0;

        for c in 0..6 {
            if t[c] > 0 {
                let d: u32;
                if (c > pos as usize) {
                    d = c as u32 - pos;
                } else {
                    d = c as u32 + 6 - pos;
                }
    
                if d > dist {
                    dist = d;
                    color = c as u32;
                }
            }
        }
        distance += dist;
        t[color as usize] = t[color as usize] - 1;
        pos = color;
    }

    

    println!("{}", distance);
}


