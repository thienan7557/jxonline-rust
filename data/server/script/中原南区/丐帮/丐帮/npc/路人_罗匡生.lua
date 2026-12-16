-- 丐帮 掌棒长老罗匡生 30级任务
-- by：Dan_Deng(2003-07-28)
-- by: xiaoyang(2004\4\22)

Include("\\script\\global\\skills_table.lua")
Include("\\script\\global\\repute_head.lua")

Include("\\script\\item\\skillbook.lua")

function main()
	UTask_gb = GetTask(8)
	Uworld128 = GetTask(128)
	if (GetSeries() == 3) and (GetFaction() == "丐帮") then
		if (UTask_gb == 30*256) and (GetLevel() >= 30) then		--30级任务
			Say("Ta phụ trách công vụ thường ngày của các phân đường, mỗi tháng các đà chủ đều trình công văn lên một lần, nhưng tháng này Triệu Đà chủ phân Đà thứ ba chưa giao tới nữa, ngươi giúp ta đi hối thúc được không?",2,"Đồng ý!/L30_get_yes","Tiếc quá! Ta có việc khác rồi /L30_get_no")
		elseif (UTask_gb == 30*256+40) and (HaveItem(81) == 1) then		--30级任务完成
			L30_prise()
		elseif (UTask_gb >= 30*256+10) and (UTask_gb < 400*256) then		--30级任务进行中
			Talk(1,"","Đi qua Dương Châu chưa vậy? Sao Triệu Đà chủ chưa đưa công văn tới nữa?")
		else
			Talk(1,"","Kim Binh càng ngày càng táo bạo, chúng ta phải hành động gì thôi!")
		end
	elseif (Uworld128 == 20) and (HaveItem(390) == 1) then
		Talk(9,"Uworld128_danger","La trưởng lão! ở đây có bức thư của Giới Vô Tà.",".....Xin hỏi Các hạ lấy thư này ở đâu?","Tại hạ với Giới Vô Tà biết nhau, ở Trường Giang nguyên đầu hắn đưa thư cho ta.","Vậy chắc không sai! Trong thư Vô Tà nói rõ ngươi rất đáng tin và nói có người muốn hại hắn.","Sao?","Chuyện này vô cùng trọng đại, tuyệt đối không được truyền ra ngoài","Tại hạ hiểu rõ!","Ta không tiện xuất đầu lộ diện! Ngươi có dám đảm trách sứ mạng này không/","Vậy ta đi ngay!")
	elseif (Uworld128 == 50) then
		Talk(5,"Uworld128_finish","La trưởng lão! Giới đại ca đã thoát hiểm.","Đa tạ bằng hữu! Nhưng ta vẫn còn lo lắng một chuyện","Xin cứ nói ra!","Giới Vô Tà là hy vọng Cái Bang, đối phương sẽ không buông tha. Mong ngươi hãy cố gắng bảo vệ y.","La trưởng lão xin yên tâm! ")
	elseif (Uworld128 == 20) then
		Talk(1,"","La trưởng lão! Giới Vô Tà quý bang nhờ tôi giao bức thư cho ông, nhưng ta đã quên mang theo.")
	elseif (Uworld128 > 20) and (Uworld128 < 50)then
		Talk(1,"","Tiểu Giới là đệ tử kỳ vọng của cái bang. Có thể đem đến phúc phần cho ngươi! ")
	else
		Talk(1,"","Kim binh càng lúc càng manh động, chúng ta cũng phải sớm hành động mới được.")
	end
end;

function L30_get_yes()
	Talk(1,"","Phân đà thứ 3 nằm ở Dương Châu, ngươi đến đó sẽ gặp được Triệu Đà chủ.")
	SetTask(8,30*256+10)
	Msg2Player("Tiếp nhận nhiệm vụ: Đến Dương Châu để hỏi nguyên nhân giao dách sách trễ của Triệu đà chủ ")
	AddNote("Tiếp nhận nhiệm vụ: Đến Dương Châu để hỏi nguyên nhân giao dách sách trễ của Triệu đà chủ ")
end;

function L30_get_no()
end;

function L30_prise()
	Talk(2,"","Trưởng lão! Ta đã đem văn thư về rồi!","Xem ra Kim binh đã thật sự hành động! Chúng ta phải cẩn hận hơn mới được. Lần này ngươi lập đượccông lớn, ta phong ngươi là đệ tử cấp 30")
	DelItem(81)
	SetTask(8,40*256)
	SetRank(40)
--	AddMagic(274)
--	AddMagic(124)
	add_gb(40)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Chúc mừng Bạn! Đã được thăng là Cái Bang Chấp Bổng đệ tử, sẽ được họcGiáng Long Chưởng; Đả Cẩu Trận. ")
	AddNote("Giải quyết được sự việc ở Thục Cương sơn, cứu được đệ tử Cái bang, được thăng là Chấp bổng đệ tử ")
end;

function Uworld128_danger()
	DelItem(390)
	SetTask(128,30)
	Msg2Player("La trưởng lão nhờ bạn đi cứu Giới Vô Tà ")
	AddNote("La trưởng lão nhờ bạn đi cứu Giới Vô Tà ")
end

function Uworld128_finish()
	if (GetTask(8) >= 70*256) and (GetTask(8) ~= 75*256) then
		Talk(1,"","Cái Bang ta có một bộ mật quyết, ngươi xứng đáng được truyền dạy!")
		if (HaveMagic(357) == -1) then		-- 必须没有技能的才给技能
			AddMagic(357,1)
		end
		if (HaveMagic(359) == -1) then		-- 必须没有技能的才给技能
			AddMagic(359,1)
		end
		CheckIsCanGet150SkillTask()
		Msg2Player("Bạn học được tuyệt kỹ của Cái bangPhi Long Tại Thiên, Thiên Hạ Vô Cẩu ")
		SetTask(128,255)
	else
	   SetTask(128,245)  --获得声望的设置变量245
	end
   add_repute = ReturnRepute(30,100,4)			-- 声望奖励：最大30点，从100级起每级递减4%
   AddRepute(add_repute)
   Msg2Player("Cứu được Giới Vô Tà, hoàn thành nhiệm vụ. Danh vọng của bạn tăng thêm "..add_repute.."điểm.")
   AddNote("Cứu được Giới Vô Tà, hoàn thành nhiệm vụ. ")
end
