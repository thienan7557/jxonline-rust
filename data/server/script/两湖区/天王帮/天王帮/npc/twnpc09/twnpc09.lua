--description: 天王帮地护法夏诚　天王50级任务
--author: yuanlan	
--date: 2003/4/28
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
-- Update: Dan_Deng(2003-08-16)

Include("\\script\\global\\skills_table.lua")

function main()
	UTask_tw = GetTask(3)
	if (GetSeries() == 0) and (GetFaction() == "天王帮") then
		if (UTask_tw == 50*256) and (GetLevel() >= 50) then
			Say("Gần đây trong Thủy trại có lời đồn là Động Đình Hồ xuất hiện <color=Red>Thủy Quái<color>, giết chết rất nhiều ngư dân, khiến cho lòng người lo sợ, ngươicó bằng lòng đi điều tra thử không? ", 2, "Đồng ý!/L50_get_yes", "Xin hãy phái người khác /L50_get_no")
		elseif (UTask_tw == 50*256+20) and (HaveItem(95) == 1) then
			L50_prise()
		elseif (UTask_tw > 50*256) and (UTask_tw < 60*256) then					--已经接到50级任务，尚未完成
			Talk(1,"","Có vài người nhìn thấy <color=Red>Thủy Quái<color>thường xuất hiện ở <color=Red>phía đông<color>. Phía Đông có một <color=Red>Sơn động thông qua đáy Động Đình hồ<color>. Ta nghi là trong động có Cổ quái!")
		else					--已经完成50级任务，尚未出师（缺省对话）
			Talk(1,"","Thiên hạ ngày nay rất hỗn độn, nhưng ý trời đã phù hộ bổn bang ")
		end
	elseif (UTask_tw >= 70*256) then							--已经出师
		Talk("Một ngày làm huynh đệ thì suốt đời là huynh đệ, ngươi nên bảo trọng ")
	else
		Talk(1,"","Ta mấy ngày nay thường nhìn thấy ngũ sắc xuất hiện trên mặt hồ! Không biết đây là điềm lành hay dữ!")
	end
end;

function L50_get_yes()
	Talk(1,"","Có vài người nhìn thấy <color=Red>Thủy Quái<color>thường xuất hiện ở <color=Red>phía đông<color>. Phía Đông có một <color=Red>Sơn động thông qua đáy Động Đình hồ<color>. Ta nghi là trong động có Cổ quái!")
	SetTask(3, 50*256+20)
	AddNote("Đến phía Đông Hiệu lệnh đài gặp Phúc Thành, nhận<color=Red> nhiệm vụ thuỷ quái<color>, đi xuống đáy Động Đình Hồ xem hư thực thế nào. ")
	Msg2Player("Đến phía Đông Hiệu lệnh đài gặp Phúc Thành, nhận nhiệm vụ thuỷ quá, đi xuống đáy Động Đình Hồ xem hư thực thế nào ")
end;

function L50_get_no()
end;

function L50_prise()
	Talk(1,"","Ngũ Sắc thạch này không chỉ có thể an định lòng người mà còn mang hạnh phúc cho bổn bang. Thật là trờimuốn giúp ta!")
	DelItem(95)
	SetTask(3, 60*256)
	SetRank(48)
--	AddMagic(42)
	add_tw(60)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Hoàn thành nhiệm vụ thủy quái, trở thành Hộ Đảo Tướng quân, học được võ công Kim Chung Tráo. ")
	AddNote("Trở lại Thiên Vương Bang, giao Ngũ sắc thạch cho Phúc Thành hoàn thành nhiệm vụ, trở thành Hộ Đảo tướng quân. ")
end;
