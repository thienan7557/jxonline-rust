-- 丐帮 掌砵长老佘三丈 入门任务、出师任务
-- by：Dan_Deng(2003-07-28)

Include("\\script\\global\\repute_head.lua")
-- T2-sects: cắt Include/hook sự kiện xuân 2008 findnpctask (allbrother_0801_*, cần GetLocalDate chưa cài)
function main()
	UTask_gb = GetTask(8)
	Uworld30 = GetByte(GetTask(30),2)
	if (GetSeries() == 3) and (GetFaction() == "丐帮") then
		if (UTask_gb == 60*256+10) then		-- 出师任务中
			if (HaveItem(211)==1) and (HaveItem(201)==1) and (HaveItem(208)==1) and (HaveItem(209)==1) and (HaveItem(210)==1) and (HaveItem(206)==1) and (HaveItem(207)==1) and (HaveItem(200)==1) and (HaveItem(205)==1) then
				L60_prise()
			else
				Talk(1,"","Chỉ cần lấy được 9 túi vải, ngươi có thể thuận lợi xuất sư. Cố gắng lên! ")
			end
		elseif (UTask_gb == 60*256) and (GetLevel() >= 50) then		--出师任务启动
			Say("Đệ tử bổn bang muốn xuất sư đều phải đi vào trong mật động tìm được 9 cái túi vải. Ngươi có gan đi vào trong mật động đó không? ",2,"Đương nhiên dám. /L60_get_yes","Đệ tử vẫn chưa muốn xuất sư /no")
		else
			Talk(1,"","Bổn bang ai cũng cực khổ, ha ha! Mọi người đoàn kết lại có thể giúp bổn bang phát dương quang đại.")
		end
	elseif (Uworld30 == 10) then		--入门任务进行中
		if (HaveItem(72) == 1) and (HaveItem(73) == 1) and (HaveItem(74) == 1) and (HaveItem(75) ==1) then
			Talk(1,"enroll_prise","Xà Trưởng lão! Đệ tử đã tìm được 4 món người cần: râu cằm, Phiến quạt, Thủ phách, Ban chỉ ")
		else
			Talk(1,""," 4 món ta cần ngươi vẫn chưa có. Ngươi kém cõi quá!")
		end
	elseif (Uworld30 == 0) and (GetLevel() >=10) and (GetFaction() ~= "丐帮") then		--入门任务启动
		Say("Đừng xem thường Khiếu hóa tử này! Tuy xin ăn để sống nhưng cũng có chút kiến thức! Có muốn thử không?",2,"Được. Để ta thử lại. /enroll_get_yes","Không, ta chỉ đến tham quan. /enroll_get_no")
	else
		Talk(1,"","Huynh đệ trong bang tuy bình thường có hơi khổ một chút nhưng mọi người đều rất đoàn kết với nhau. Có cơm cùng ăn, có rượu cùng uống! Người ngoài không thể nào hiểu được cái khoái lạc của chúng ta!")
	end
end;

function enroll_get_yes()
	Talk(1, "", "Được rồi! Ta để cho ngươi tự thử xem! Ngươi hãy đến thành Dương Châu để lấy bốn món: râu cằm, Phiến quạt, Thủ phách, Ban chỉ vầ đây")
	Uworld30 = SetByte(GetTask(30),2,10)
	SetTask(30,Uworld30)
	AddNote("Nhận nhiệm vụ tiếp theo: Đi Dương Châu thành lấy 4 món vật: Hồ Tu, Phiến Tử, Thủ Phách, Bản Chỉ ")
	Msg2Player("Nhận nhiệm vụ tiếp theo: Đi Dương Châu thành lấy 4 món vật: Hồ Tu, Phiến Tử, Thủ Phách, Bản Chỉ ")
end;

function enroll_prise()
	Talk(1,"","Ha ha ha! Ngươi đúng là có khiếu ăn xin! Tốt! Ta sẽ nhận ngươi làm đệ tử ký danh! ")
	DelItem(72)
	DelItem(73)
	DelItem(74)
	DelItem(75)
	i = ReturnRepute(15,29,2)		-- 缺省声望，最大无损耗等级，每级递减
	AddRepute(i)
	Uworld30 = SetByte(GetTask(30),2,127)
	SetTask(30,Uworld30)
	AddNote("Hoàn thành nhiệm vụ, trở thành đệ tử chính thức <color=Red>của Cái Bang<color>. ")
	Msg2Player("Hoàn thành nhiệm vụ, trở thành đệ tử chính thức của Cái Bang ")
end;

function L60_get_yes()
	SetTask(8,60*256+10)
	AddNote("Nhận nhiệm vụ xuất sư: Đi vào trong mật động, tìm được 9 cái túi vải ")
	Msg2Player("Nhận nhiệm vụ xuất sư: Đi vào trong mật động, tìm được 9 cái túi vải ")
end;

function L60_prise()
	DelItem(211)
	DelItem(201)
	DelItem(208)
	DelItem(209)
	DelItem(210)
	DelItem(206)
	DelItem(207)
	DelItem(200)
	DelItem(205)
	SetRank(68)
	SetTask(8, 70*256)
	SetFaction("")
	SetCamp(4)
	SetCurCamp(4)
	AddNote("Mang 5 cái túi vải trở về Cái Bang, hoàn thành nhiệm vụ xuất sư, được phong Tiêu Diêu thần cái. ")
	Msg2Player("Chúc mừng Bạn! Đã thuận lợi xuất sư. Được phong là Tiêu diêu thần cái ")
end;

function no()
end;
