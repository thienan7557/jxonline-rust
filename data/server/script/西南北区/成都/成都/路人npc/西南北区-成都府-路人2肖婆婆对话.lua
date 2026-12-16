--西南北区 成都府 路人2肖婆婆对话
-- update by xiaoyang(2004\4\16) 娥眉90级任务

Include("\\script\\global\\repute_head.lua")

function main(sel)
	Uworld125 = GetTask(125)
	Uworld36 = GetByte(GetTask(36),1)
	if (Uworld125 < 10) and (Uworld36 == 127) and GetRepute and GetReputeLevel and (GetReputeLevel(GetRepute()) >= 5) and (GetLevel() >= 90) and (GetFaction() ~= "峨嵋派") then
		Talk(8,"Uworld125_task","Đào lý xuân phong nhất bôi tửu, giang hồ dạ vũ thập niên đăng. Các hạ lưu lạc trong giang hồ không thấy mệt sao?","Thế gian vẫn còn nhiều khổ ải, dù có mệt mỏi cũng phải kiên trì. Chẳng lẽ đứng nhìn xem thế đạo luân hồi, cam tâm nước chảy bèo trôi, thân này võ công không còn ý nghĩa gì nữa!","Tốt! Tuổi trẻ nhưng có chí khí! Ta có một nhiệm vụ này, ngươicó dám làm không?","Là nhiệm vụ gì?","Nga Mi phái sáng chế ra một bộ Vô Tự Thiên Thư có tuyệt thế võ công đã từng được lưu truyền. Trước đây không lâu ta nhận được tin bộ Thiên Thư này đã xuất hiện ở gần khu vực núi Thanh Thành, nhưng chưa có ai tìm được. Ngươi có thể đi một chuyến được không?","Bà không sợ sau khi lấy được bí kiếp ta sẽ chiếm làm của riêng sao?","Ha! Ha! Ha!...Vô Tự Thiên Thư chỉ ai có duyên mới đọc được. Cho dù tìm được rồi, không có cách để mở ra cũng chỉ là uổng công. Cả thiên hạ này, e rằng chỉ có bà bà ta mới đọc được!","Hóa ra như thế.")
   elseif (Uworld125 == 15) and (HaveItem(388) == 1) then
   	Talk(10,"Uworld125_fire","Thế nào? Không uổng phí công sức chứ?","Đệ tử đã lấy được rồi.","Đưa ta xem...Quả là Vô Tự Thiên Thư rồi.","Xem ra tại hạ là người thật có duyên.","Mật tịch mà ngươi đang giữ, giang hồ không biết bao nhiêu người thèm muốn!","Cuối cùng cũng đưa về an toàn.","Vẫn chưa xong! Ta nói cho ngươi biết, ta chính là đệ tử của Nga Mi phái ẩn náu tại Thành Đô này. Chưởng môn Thanh Hiểu Sư Thái vừa có mật lệnh giao nhiệm vụ mới cho ngươi! Hãy mau thi hành!","Tòn bà bà thì sao?","Ta sẽ giúp ngươi ngăn cản những tên đạo tặc muốn cướp mật tịch!","Tuân lệnh!")
   elseif (Uworld125 == 30) and (HaveItem(389) == 1) then
   	Talk(6,"Uworld125_change","Rốt cuộc ngươi cũng đã đến?","Sao?","Vừa nhận được bồ câu đưa thư của chưởng môn, gọi ngươi lập tức quay về Nga Mi","Lại có việc gì ư?","Trong thư không nói rõ, nhưng theo lởi của Chưởng môn, thì việc này rất cần kíp!","Ta lập tức đi ngay!")
   elseif (Uworld125 == 10) then
   	Talk(2,"","Thế nào? Không tìm được Thiên Thư hả?","Xin đừng tức giận! Đệ tử nhất định sẽ tìm được!")
   elseif (Uworld125 == 20) and (HaveItem(388) == 0) then
   	Talk(1,"","Thiên Thư phải giao về cho chưởng môn Thanh Hiểu sư thái Nga Mi, không phải giao cho lão là xong việc")
		AddEventItem(388)
		Msg2Player("Đoạt được Vô Tự Thiên Thư của Nga Mi ")
   elseif (Uworld125 == 30) then
   	Talk(1,"","Ngươi không có Nga mi lệnh tiễn,làm sao chứng minh ngươi đã giao cho chưởng môn?")
   elseif (Uworld125 >= 50) then
   	Talk (1,"","Tiểu tử, giang hồ hiểm ác, cần phải bảo trọng thân mình. ")
   else
		Talk(1,"","Tiểu Hỗn Hỗn đó thật là một con ngựa làm hại cả đàn, không trộm gà bắt chó, thì ức hiếp nữ nhi, gây phiền phức cho mọi người, gà chó gìcũng không yên, cũng không có người quản.")
	end
end

function Uworld125_task()
	if (GetCamp() == 0) and (GetTask(75) < 255) then		-- 白名未学野球拳的，不允许接任务
		Talk(1,"","Xem dáng ngươi nhu nhược yếu đuối, không chịu nổi gió sương! Ta chỉ nói đùa thôi, người nên luyện võ công, sau đó rồi hãy nói. ")
	else
		Say("Sau khi xong việc, ta sẽ hậu tạ! Ra giang hồ cần phải có lộ phí.",2,"Được, đệ tử sẽ đi một chuyến đến Thanh Thành. /Uworld125_yes","Kẻ hèn này còn có việc, e rằng khó mà tuân mệnh được. /Uworld125_no")
	end
end

function Uworld125_yes()
	SetTask(125,10)
	Msg2Player("Tuân lệnh Tiêu bà bà đi thanh Thành tìm bí kiếp ")
	AddNote("Tuân lệnh Tiêu bà bà đi thanh Thành tìm bí kiếp ")
end

function Uworld125_no()
end

function Uworld125_fire()
	SetTask(125,20)
	Earn(10000)
	Msg2Player("Tiêu bà bà đáp tạ bạn 10000 lượng bạc, đồng thời nhờ bạn hãy đem Thiên Thư đến tặng cho Nga Mi. ")
	AddNote("Thay Tiêu bà bà tặng Thiên Thư cho Nga Mi ")
end

function Uworld125_change()
	SetTask(125,40)
	DelItem(389)
	Msg2Player("Nhận được chim bồ câu đưa thư của Thanh Hiếu sư thái, trở lên Nga Mi ")
	AddNote("Nhận được chim bồ câu đưa thư của Thanh Hiếu sư thái, trở lên Nga Mi ")
end
