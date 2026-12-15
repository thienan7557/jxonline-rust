-- script viet hoa By http://tranhba.com  TimerHead.lua 
-- script viet hoa By http://tranhba.com  By: Dan_Deng(2003-08-23) tính giờ khí tương quan công cụ 

FramePerSec = 18 -- script viet hoa By http://tranhba.com  mỗi giây tránh đếm làm thành thường lượng xử lý 
CTime = 600 -- script viet hoa By http://tranhba.com  mỗi canh giờ theo như 600 giây #10 phút # tính toán 

function GetRestSec(i) -- script viet hoa By http://tranhba.com  trực tiếp trở về tính giờ khí còn thừa lại giây đếm 
return floor(GetRestTime(i) / FramePerSec) 
end; 

function GetRestCTime(i) -- script viet hoa By http://tranhba.com  lấy được tính giờ khí còn thừa lại thời gian , lớn hơn một canh giờ lúc theo như Trung quốc thời gian chuyển đổi 
x = floor(GetRestTime(i) / FramePerSec) 
if (x < CTime) then -- script viet hoa By http://tranhba.com  chưa đủ một canh giờ 
y = x.." giây " 
else 
y = floor(x / CTime).." cá canh giờ " 
end 
return y 
end; 

function GetTimerTask(i) -- script viet hoa By http://tranhba.com  thông qua tính giờ khí ID số giải tích tương ứng nhiệm vụ 

end
