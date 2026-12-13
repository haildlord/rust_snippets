#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub price: u64,
    pub size: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fill {
    pub source: usize,
    pub price: u64,
    pub lots: u64,
}


// # Take `want`, it get `Vec`, from 0 to n makers
pub fn split_pro_rata(want: u64, sizes: &[u64], rotate_from: usize) -> Vec<u64> {
    
    let total : u64 = sizes.iter().sum();
    if want >= total {
        return Vec::from(sizes);
    }
    
    let mut fills : Vec<u64> = sizes.iter().map(|&size| {
        ((size as u128 * want as u128)/  total as u128) as u64   
    }).collect();    
    
    let filled : u64 = fills.iter().sum();
    let mut left : u64 = want - filled;
    let n = sizes.len();
    let mut index : usize = rotate_from % n;
    
    while left > 0 {
    
        if(sizes[index] - fills[index] > 0){
             fills[index] += 1;
             left         -= 1;
        }
        
        index = (index + 1) % n;
    }
    
    
    fills
}
pub fn take_buy(sources: &[Vec<Level>], want: u64, limit_price: u64, rotate_from: usize) -> Vec<Fill> {
    
    // sources = [
    //     vec![ Level { price: 100, size: 10 }, Level { price: 105, size: 5 } ], // index 0 = Maker A
    //     vec![ Level { price: 100, size: 20 }, Level { price: 102, size: 8 } ], // index 1 = Maker B
    //     vec![ Level { price: 105, size: 50 } ],                                // index 2 = Limit Book
    // ];
    
    // let prices : Vec<Level> = sources.iter().flatten().copied().collect(); -> [Level { price: 100, size: 10 }, Level { price: 105, size: 5 }, Level { price: 100, size: 20 }, Level { price: 102, size: 8 }, Level { price: 105, size: 50 }]
    let mut prices : Vec<u64> = sources.iter().flatten().map(|level| level.price).filter(|&price| price <= limit_price).collect();
    prices.sort_unstable();
    prices.dedup();
    
    // prices = [price1, price2, price3, .. limit_price] such that price1 !== price2 && price1 < price2
     let mut left = want;
     let mut fills : Vec<Fill> = Vec::new();
     
    for price in prices {
        
        if left <= 0 {
            break;
        } 
        
        let sizes : Vec<u64> = sources.iter().map(|source| {
            source.iter().filter(|level| level.price == price).map(|level| level.size).sum()
        }).collect();
        
        let split : Vec<u64> = split_pro_rata(left, &sizes, rotate_from);
        
        for (source, &lots) in split.iter().enumerate(){
            if lots > 0 {
                fills.push(Fill {source, price, lots});
                left -= lots;
            }
        }
    }
    
    fills
}

fn main() {}