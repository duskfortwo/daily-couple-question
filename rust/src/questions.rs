use crate::{Question, Theme};

const fn q(id: &'static str, theme: Theme, text: &'static str) -> Question {
    Question { id, theme, text }
}

/// The full deck, grouped by theme. The daily order is a shuffle of this list.
pub static QUESTIONS: [Question; 180] = [
    q(
        "today-01",
        Theme::Today,
        "What part of today would you like to keep, even if nobody else noticed it?",
    ),
    q(
        "today-02",
        Theme::Today,
        "When did today finally start to slow down for you?",
    ),
    q(
        "today-03",
        Theme::Today,
        "What did you carry through the day that you can put down now?",
    ),
    q(
        "today-04",
        Theme::Today,
        "Which conversation from today is still going on in your head?",
    ),
    q(
        "today-05",
        Theme::Today,
        "What was the kindest thing that happened near you today?",
    ),
    q(
        "today-06",
        Theme::Today,
        "Where were you today when you felt most like yourself?",
    ),
    q(
        "today-07",
        Theme::Today,
        "What took more out of you today than it looked like from the outside?",
    ),
    q(
        "today-08",
        Theme::Today,
        "What did you almost message me about today, and what stopped you?",
    ),
    q(
        "today-09",
        Theme::Today,
        "If today had a color, what would it be and why?",
    ),
    q(
        "today-10",
        Theme::Today,
        "What small thing went right today without anyone planning it?",
    ),
    q(
        "today-11",
        Theme::Today,
        "What did you leave unfinished today, and how does it feel to leave it there?",
    ),
    q(
        "today-12",
        Theme::Today,
        "What surprised you about your own mood today?",
    ),
    q(
        "today-13",
        Theme::Today,
        "What would have made today one notch gentler?",
    ),
    q(
        "today-14",
        Theme::Today,
        "What did you learn today that you didn't set out to learn?",
    ),
    q(
        "today-15",
        Theme::Today,
        "How would you like the last hour of this day to feel?",
    ),
    q(
        "us-01",
        Theme::Us,
        "What is something we do without thinking that would look like love to a stranger?",
    ),
    q(
        "us-02",
        Theme::Us,
        "When have you felt we were most clearly on the same side?",
    ),
    q(
        "us-03",
        Theme::Us,
        "What do we handle better now than we did in our first year?",
    ),
    q(
        "us-04",
        Theme::Us,
        "Which of our habits would you protect if life got very busy?",
    ),
    q(
        "us-05",
        Theme::Us,
        "What do you think we have taught each other without meaning to?",
    ),
    q(
        "us-06",
        Theme::Us,
        "What kind of silence between us do you like best?",
    ),
    q(
        "us-07",
        Theme::Us,
        "What do I do that tells you I am listening?",
    ),
    q(
        "us-08",
        Theme::Us,
        "Where do we balance each other out, and where do we lean the same way?",
    ),
    q(
        "us-09",
        Theme::Us,
        "What is a phrase only we would understand, and what does it really mean to you?",
    ),
    q(
        "us-10",
        Theme::Us,
        "When do we feel most like a team in an ordinary week?",
    ),
    q(
        "us-11",
        Theme::Us,
        "What have we quietly forgiven each other for?",
    ),
    q(
        "us-12",
        Theme::Us,
        "What would you say our relationship is good at?",
    ),
    q(
        "us-13",
        Theme::Us,
        "What part of our story do you find yourself telling other people?",
    ),
    q(
        "us-14",
        Theme::Us,
        "What has stayed exactly the same between us, and how do you feel about that?",
    ),
    q(
        "us-15",
        Theme::Us,
        "What could we do a little more slowly together?",
    ),
    q(
        "memory-01",
        Theme::Memory,
        "Which ordinary evening with me do you still remember clearly?",
    ),
    q(
        "memory-02",
        Theme::Memory,
        "What sound takes you straight back to being small?",
    ),
    q(
        "memory-03",
        Theme::Memory,
        "What place that no longer exists do you miss the most?",
    ),
    q(
        "memory-04",
        Theme::Memory,
        "What do you remember about the light on a day that mattered to you?",
    ),
    q(
        "memory-05",
        Theme::Memory,
        "What were you like in the year before we met?",
    ),
    q(
        "memory-06",
        Theme::Memory,
        "Which smell belongs to a happy time in your life?",
    ),
    q(
        "memory-07",
        Theme::Memory,
        "What did you believe about love when you were fifteen?",
    ),
    q(
        "memory-08",
        Theme::Memory,
        "What is an early memory of us that has changed meaning over time?",
    ),
    q(
        "memory-09",
        Theme::Memory,
        "Which meal from your past would you like to sit down to once more, and who was there?",
    ),
    q(
        "memory-10",
        Theme::Memory,
        "What did bedtime look like in the house where you grew up?",
    ),
    q(
        "memory-11",
        Theme::Memory,
        "What did an older person once tell you that you only understood later?",
    ),
    q(
        "memory-12",
        Theme::Memory,
        "Which goodbye has stayed with you, and why that one?",
    ),
    q(
        "memory-13",
        Theme::Memory,
        "What is a photograph you wish somebody had taken?",
    ),
    q(
        "memory-14",
        Theme::Memory,
        "What did you use to do for hours that you have since forgotten to do?",
    ),
    q(
        "memory-15",
        Theme::Memory,
        "What moment with me would you have stretched out if you could?",
    ),
    q(
        "home-01",
        Theme::Home,
        "When does this place feel most like home to you?",
    ),
    q(
        "home-02",
        Theme::Home,
        "Which corner of our home, or a home you imagine for us, is yours at the end of the day?",
    ),
    q(
        "home-03",
        Theme::Home,
        "What does a home need to have before you can truly relax in it?",
    ),
    q(
        "home-04",
        Theme::Home,
        "What sound in the house do you find comforting?",
    ),
    q(
        "home-05",
        Theme::Home,
        "What did your childhood home get right?",
    ),
    q(
        "home-06",
        Theme::Home,
        "What would you like people to feel when they walk through our door?",
    ),
    q(
        "home-07",
        Theme::Home,
        "Which everyday object would you be sad to lose, and what is its story?",
    ),
    q(
        "home-08",
        Theme::Home,
        "What could we change in the evenings to make home feel softer?",
    ),
    q(
        "home-09",
        Theme::Home,
        "What household task do you secretly find calming?",
    ),
    q(
        "home-10",
        Theme::Home,
        "How do you know when you have really arrived home, not just come through the door?",
    ),
    q(
        "home-11",
        Theme::Home,
        "What does a perfect quiet Sunday at home look like to you?",
    ),
    q(
        "home-12",
        Theme::Home,
        "What tradition would you like our home to be known for?",
    ),
    q(
        "home-13",
        Theme::Home,
        "Which window, in any place you have lived, had your favorite view?",
    ),
    q(
        "home-14",
        Theme::Home,
        "What makes a room feel like it belongs to both of us?",
    ),
    q(
        "home-15",
        Theme::Home,
        "What do you miss about home when you are away from it?",
    ),
    q(
        "gratitude-01",
        Theme::Gratitude,
        "What did someone do for you this week that deserves a second thank-you?",
    ),
    q(
        "gratitude-02",
        Theme::Gratitude,
        "What is something I do that you appreciate but rarely mention?",
    ),
    q(
        "gratitude-03",
        Theme::Gratitude,
        "What do you have now that you once quietly hoped for?",
    ),
    q(
        "gratitude-04",
        Theme::Gratitude,
        "Who made your life easier recently without making a fuss about it?",
    ),
    q(
        "gratitude-05",
        Theme::Gratitude,
        "What part of your body are you thankful to today, and what did it do for you?",
    ),
    q(
        "gratitude-06",
        Theme::Gratitude,
        "Which difficult thing are you now almost glad you went through?",
    ),
    q(
        "gratitude-07",
        Theme::Gratitude,
        "What simple comfort never loses its charm for you?",
    ),
    q(
        "gratitude-08",
        Theme::Gratitude,
        "Whose patience with you made a real difference in your life?",
    ),
    q(
        "gratitude-09",
        Theme::Gratitude,
        "What about our life together would you miss first if it paused for a month?",
    ),
    q(
        "gratitude-10",
        Theme::Gratitude,
        "What was given to you, not bought, that you still treasure?",
    ),
    q(
        "gratitude-11",
        Theme::Gratitude,
        "What about this season of the year are you thankful for?",
    ),
    q(
        "gratitude-12",
        Theme::Gratitude,
        "Which teacher, neighbor or stranger do you still think of warmly?",
    ),
    q(
        "gratitude-13",
        Theme::Gratitude,
        "What is a freedom in your life that you sometimes forget you have?",
    ),
    q(
        "gratitude-14",
        Theme::Gratitude,
        "What have I helped you with that mattered more than I probably know?",
    ),
    q(
        "gratitude-15",
        Theme::Gratitude,
        "What went quietly well for us this month?",
    ),
    q(
        "rest-01",
        Theme::Rest,
        "What does being properly rested feel like for you?",
    ),
    q(
        "rest-02",
        Theme::Rest,
        "What keeps your mind awake when your body is ready to sleep?",
    ),
    q(
        "rest-03",
        Theme::Rest,
        "How did the people around you growing up treat rest?",
    ),
    q(
        "rest-04",
        Theme::Rest,
        "What would you do with one entirely unclaimed evening?",
    ),
    q(
        "rest-05",
        Theme::Rest,
        "What helps you more at the end of a hard day: company, quiet, or some mix of the two?",
    ),
    q(
        "rest-06",
        Theme::Rest,
        "Where in your week is there room to breathe, and where is there none?",
    ),
    q(
        "rest-07",
        Theme::Rest,
        "What do you do that looks like rest but doesn't really restore you?",
    ),
    q(
        "rest-08",
        Theme::Rest,
        "When did you last feel unhurried, and what made that possible?",
    ),
    q(
        "rest-09",
        Theme::Rest,
        "What would you need from me to rest without feeling guilty?",
    ),
    q(
        "rest-10",
        Theme::Rest,
        "What time of the evening do you like best, and what do you like about it?",
    ),
    q(
        "rest-11",
        Theme::Rest,
        "What could we say no to this month so that we both have more room?",
    ),
    q(
        "rest-12",
        Theme::Rest,
        "What does your ideal slow morning start with?",
    ),
    q(
        "rest-13",
        Theme::Rest,
        "Which place makes your shoulders drop as soon as you get there?",
    ),
    q(
        "rest-14",
        Theme::Rest,
        "What are you tired of in a way that sleep doesn't fix?",
    ),
    q(
        "rest-15",
        Theme::Rest,
        "What little ritual could mark the end of the day for us?",
    ),
    q(
        "closeness-01",
        Theme::Closeness,
        "What kind of touch says \"I'm here\" to you without any words?",
    ),
    q(
        "closeness-02",
        Theme::Closeness,
        "When do you feel closest to me in a normal week?",
    ),
    q(
        "closeness-03",
        Theme::Closeness,
        "What makes it easy for you to open up, and what makes it harder?",
    ),
    q(
        "closeness-04",
        Theme::Closeness,
        "What do you wish I would ask you about more often?",
    ),
    q(
        "closeness-05",
        Theme::Closeness,
        "How do you like to be comforted when you are sad?",
    ),
    q(
        "closeness-06",
        Theme::Closeness,
        "What is something about you that took me a while to understand?",
    ),
    q(
        "closeness-07",
        Theme::Closeness,
        "When have you felt really seen by me?",
    ),
    q(
        "closeness-08",
        Theme::Closeness,
        "What does tenderness look like to you on a busy day?",
    ),
    q(
        "closeness-09",
        Theme::Closeness,
        "What helps you find your way back to me after we have been distant?",
    ),
    q(
        "closeness-10",
        Theme::Closeness,
        "What do you find beautiful about me that has nothing to do with how I look?",
    ),
    q(
        "closeness-11",
        Theme::Closeness,
        "What did you learn about showing affection from the family you grew up in?",
    ),
    q(
        "closeness-12",
        Theme::Closeness,
        "What is a compliment you have never quite been able to believe?",
    ),
    q(
        "closeness-13",
        Theme::Closeness,
        "How do you let me know you need me, when you don't say it outright?",
    ),
    q(
        "closeness-14",
        Theme::Closeness,
        "What makes a hug feel like a real one to you?",
    ),
    q(
        "closeness-15",
        Theme::Closeness,
        "What would you like more of between us, in small everyday amounts?",
    ),
    q(
        "tender-01",
        Theme::Tender,
        "What worry has been visiting you most often lately?",
    ),
    q(
        "tender-02",
        Theme::Tender,
        "What are you being too hard on yourself about at the moment?",
    ),
    q(
        "tender-03",
        Theme::Tender,
        "What do you need to hear tonight?",
    ),
    q(
        "tender-04",
        Theme::Tender,
        "What is a fear you have outgrown, and how did it leave?",
    ),
    q(
        "tender-05",
        Theme::Tender,
        "What feels heavier to say out loud than it should?",
    ),
    q(
        "tender-06",
        Theme::Tender,
        "When you are upset, what do you hope I will notice first?",
    ),
    q(
        "tender-07",
        Theme::Tender,
        "What disappointment are you still making peace with?",
    ),
    q(
        "tender-08",
        Theme::Tender,
        "How can I tell the difference between you wanting help and you wanting company?",
    ),
    q(
        "tender-09",
        Theme::Tender,
        "What do you find hard to ask for, even from me?",
    ),
    q(
        "tender-10",
        Theme::Tender,
        "What did you need as a child that you try to give to others now?",
    ),
    q(
        "tender-11",
        Theme::Tender,
        "What is a mistake you have learned to look at kindly?",
    ),
    q(
        "tender-12",
        Theme::Tender,
        "What unspoken pressure are you under right now?",
    ),
    q(
        "tender-13",
        Theme::Tender,
        "What tends to bring you close to tears, and what is usually underneath it?",
    ),
    q(
        "tender-14",
        Theme::Tender,
        "What would you like us to do differently the next time we disagree?",
    ),
    q(
        "tender-15",
        Theme::Tender,
        "What part of your life feels uncertain, and what would make it easier to live with?",
    ),
    q(
        "growth-01",
        Theme::Growth,
        "In what way are you softer than you were five years ago?",
    ),
    q(
        "growth-02",
        Theme::Growth,
        "What are you slowly getting better at that nobody claps for?",
    ),
    q(
        "growth-03",
        Theme::Growth,
        "What have you changed your mind about since we met?",
    ),
    q(
        "growth-04",
        Theme::Growth,
        "Which of your qualities took you the longest to like?",
    ),
    q(
        "growth-05",
        Theme::Growth,
        "What are you ready to stop proving?",
    ),
    q(
        "growth-06",
        Theme::Growth,
        "What boundary have you set that you are proud of?",
    ),
    q(
        "growth-07",
        Theme::Growth,
        "What would you attempt if it were fine to be bad at it for a year?",
    ),
    q(
        "growth-08",
        Theme::Growth,
        "What does courage look like in your life right now?",
    ),
    q(
        "growth-09",
        Theme::Growth,
        "What advice do you keep giving that you could use yourself?",
    ),
    q(
        "growth-10",
        Theme::Growth,
        "What did a failure teach you that a success could not have?",
    ),
    q(
        "growth-11",
        Theme::Growth,
        "Which version of you are you most grateful to, and what did they do?",
    ),
    q(
        "growth-12",
        Theme::Growth,
        "What are you curious about lately that has no practical use?",
    ),
    q(
        "growth-13",
        Theme::Growth,
        "What does the word \"enough\" mean to you these days?",
    ),
    q(
        "growth-14",
        Theme::Growth,
        "What old habit are you ready to let go of, and what did it once do for you?",
    ),
    q(
        "growth-15",
        Theme::Growth,
        "How would you like me to support the person you are becoming?",
    ),
    q(
        "family-01",
        Theme::Family,
        "What did you admire about the adults around you when you were young?",
    ),
    q(
        "family-02",
        Theme::Family,
        "Which family saying still runs through your mind, and what do you make of it now?",
    ),
    q(
        "family-03",
        Theme::Family,
        "What trait do you share with someone in your family, happily or not?",
    ),
    q(
        "family-04",
        Theme::Family,
        "What does family mean to you beyond the people you are related to?",
    ),
    q(
        "family-05",
        Theme::Family,
        "What story about your family do you wish you knew more of?",
    ),
    q(
        "family-06",
        Theme::Family,
        "Which friend has known the most versions of you?",
    ),
    q(
        "family-07",
        Theme::Family,
        "What would you like to pass on, to children or to anyone who comes after us?",
    ),
    q(
        "family-08",
        Theme::Family,
        "What would you gladly leave behind from the way you were raised?",
    ),
    q(
        "family-09",
        Theme::Family,
        "Who in your life could use a call from you, and what would you say?",
    ),
    q(
        "family-10",
        Theme::Family,
        "What did love look like between the grown-ups you grew up with?",
    ),
    q(
        "family-11",
        Theme::Family,
        "How have your friendships changed in the last few years?",
    ),
    q(
        "family-12",
        Theme::Family,
        "Whose voice do you hear when you have a decision to make?",
    ),
    q(
        "family-13",
        Theme::Family,
        "What have you come to understand about a parent or caregiver only as an adult?",
    ),
    q(
        "family-14",
        Theme::Family,
        "Which person you have lost would you have liked me to spend an evening with?",
    ),
    q(
        "family-15",
        Theme::Family,
        "What makes someone feel like family to you?",
    ),
    q(
        "future-01",
        Theme::Future,
        "What are you quietly looking forward to?",
    ),
    q(
        "future-02",
        Theme::Future,
        "What would you like a normal weekday to feel like for us a decade from now?",
    ),
    q(
        "future-03",
        Theme::Future,
        "What do you hope we never become too busy for?",
    ),
    q(
        "future-04",
        Theme::Future,
        "What place would you like us to know well, rather than just visit?",
    ),
    q(
        "future-05",
        Theme::Future,
        "What do you hope is still true about us when we are old?",
    ),
    q(
        "future-06",
        Theme::Future,
        "What dream of yours has changed shape without disappearing?",
    ),
    q(
        "future-07",
        Theme::Future,
        "What would you like to be able to say about this year when it ends?",
    ),
    q(
        "future-08",
        Theme::Future,
        "What is something you want us to make together, of any size?",
    ),
    q(
        "future-09",
        Theme::Future,
        "What kind of older person do you hope to be?",
    ),
    q(
        "future-10",
        Theme::Future,
        "Which decision ahead of us would you like to talk through slowly?",
    ),
    q(
        "future-11",
        Theme::Future,
        "What would you do with your days if money took care of itself?",
    ),
    q(
        "future-12",
        Theme::Future,
        "What is a promise you would like us to renew?",
    ),
    q(
        "future-13",
        Theme::Future,
        "What do you want to remember about this stage of life once it has passed?",
    ),
    q(
        "future-14",
        Theme::Future,
        "What small first step could we take toward something we keep postponing?",
    ),
    q(
        "future-15",
        Theme::Future,
        "What do you hope someone says about the way we loved each other?",
    ),
    q(
        "wonder-01",
        Theme::Wonder,
        "What have you stopped to look at recently, just because it was beautiful?",
    ),
    q(
        "wonder-02",
        Theme::Wonder,
        "What kind of weather suits your inner life right now?",
    ),
    q(
        "wonder-03",
        Theme::Wonder,
        "Which song feels like nighttime to you, and what does it bring up?",
    ),
    q(
        "wonder-04",
        Theme::Wonder,
        "What do you think about when you look at a clear night sky?",
    ),
    q(
        "wonder-05",
        Theme::Wonder,
        "What question have you carried for years without needing an answer?",
    ),
    q(
        "wonder-06",
        Theme::Wonder,
        "What does the sea, a forest or a mountain do for you that a city can't?",
    ),
    q(
        "wonder-07",
        Theme::Wonder,
        "Which book, film or picture has kept you company the longest?",
    ),
    q(
        "wonder-08",
        Theme::Wonder,
        "What do you believe in that you couldn't prove to anyone?",
    ),
    q(
        "wonder-09",
        Theme::Wonder,
        "When were you last moved by a complete stranger?",
    ),
    q(
        "wonder-10",
        Theme::Wonder,
        "What makes time go slowly for you, in a good way?",
    ),
    q(
        "wonder-11",
        Theme::Wonder,
        "What do you find mysterious about me, even now?",
    ),
    q(
        "wonder-12",
        Theme::Wonder,
        "What part of the natural world would you most like to understand?",
    ),
    q(
        "wonder-13",
        Theme::Wonder,
        "If this chapter of our life had a title, what would you call it and why?",
    ),
    q(
        "wonder-14",
        Theme::Wonder,
        "What is something ordinary that still amazes you when you really think about it?",
    ),
    q(
        "wonder-15",
        Theme::Wonder,
        "What would you put in a letter to be opened by us in twenty years?",
    ),
];
