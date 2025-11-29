trait Course {
    fn get_overview(&self) -> String;
}

struct Workshop {
    title: String,
    instructor: String,
    duration: String,
}

struct Seminar {
    title: String,
    speaker: String,
    location: String,
}

impl Course for Workshop {
    fn get_overview(&self) -> String {
        format!(
            "Workshop title: {} Workshop Instructor: {} Workshop duration: {}",
            self.title, self.instructor, self.duration
        )
    }
}

impl Course for Seminar {
    fn get_overview(&self) -> String {
        format!(
            "Seminar title: {} Seminar Speaker: {} Seminar location: {}",
            self.title, self.speaker, self.location
        )
    }
}

fn print_course_overview<T: Course>(course: T) {
    println!("{}", course.get_overview());
}

fn main() {
    let workshop = Workshop {
        title: "Learning Rust".to_owned(),
        instructor: "Code Eater".to_owned(),
        duration: "13 Hour".to_owned(),
    };

    let seminar = Seminar {
        title: "Web Development".to_owned(),
        speaker: "Vinaypartap Singh".to_owned(),
        location: "Online".to_owned(),
    };

    print_course_overview(workshop);
    print_course_overview(seminar);
}
