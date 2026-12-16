--description: 峨嵋派叶冰痕
--author: yuanlan	
--date: 2003/3/3
--update: Dan_Deng(2003-07-22), 加入门派任务的等级要求
--update: Dan_Deng(2003-07-24), 加“重返门派”任务
-- Update: Dan_Deng(2003-08-12)
-- Update: Dan_Deng(2003-09-21)重新设计重返门派与镇派绝学相关（取消与此脚本相关部份）
-- Update: Dan_Deng(2004-01-13)重新设计入门任务，改为记名弟子任务

function main()
	UTask_em = GetTask(1)
	UTask_cy = GetTask(6)
	Uworld36 = GetByte(GetTask(36),1)
	if (Uworld36 == 0)	and (GetLevel() >= 10) and (GetFaction() ~= "峨嵋派") then			-- 任务启动
		Say("Nga Mi sơn là vùng đất thiêng liêng một cõi của Nga Mi, không đón tiếp kẻ phàm trần dung tục.Ngươi có hứng thú xông vào Liên Hoàn quan sao?", 2, "Để ta thử xem. /Uworld36_get_yes", "Ta chấp nhận thua cuộc /no")
	elseif (Uworld36 == 20) then 					--完成第一关
		Talk(1,"","Ngươi có thể tiếp tục thử thách, vị tiếp theo là Sư muội <color=Red>Tần ỷ Phong<color> ở <color=Red>Nghênh Khách Thạch<color>")
--	elseif ((UTask_em > 5*256) and (UTask_em < 10*256)) then 					--尚未入门（可取消入门任务）
--		Say("叶冰痕：要想加入本派，必须先通过茶琴书的考验，然后再闯钻天坡得到白玉如意，你都做到了吗？",2,"我不想加入峨嵋派了/enroll_cancel","继续接受考验/no")
	elseif (GetFaction() == "峨嵋派") then   				--已经入门，尚未出师
		Talk(1,"","Sư muội! Có thích uống trà không?")
	else							--其它对话
		Talk(1,"","Thạch chiển khinh phi sắt sắt trần; Nhũ hương phanh xuất tiến khê xuân; Thế gian tuyệt phẩm nhân nan thức; Nhàn đối trà kinh ức cố nhân..")
	end
end;

function Uworld36_get_yes()
	AddNote("Gặp Diệp Băng Ngân, nhận nhiệm vụ xông Liên Hoàn Quan ")
	Msg2Player("Gặp Diệp Băng Ngân, nhận nhiệm vụ xông Liên Hoàn Quan ")
	Talk(3, "select", "Khá lắm! Muội cần qua <color=Red>4 ải<color>, chỗ của ta là <color=Red>ải thứ 1<color>.", "Ta rất thích uống trà, nào cùng ta uống 3 ly! Chỉ cần muội có thể trả lời 3 câu hỏi vể trà, là có thể qua ải thuận lợi!.", "Nếu không trả lời được, hãy quay về đi! Nga Mi Sơn không hoan nghênh những kẻ tầm thường!")
end;

function no()
end;

------------------- 入门任务问答 -----------------------
function select()
	Msg2Player("Dùng xong chén trà thứ nhất, trả lời câu hỏi thứ nhất. ")
	Say("Ly thứ nhất là Thiết Quan Âm, muội có biết Thiết Quan Âm thuộc loại trà nào không?", 3, "Hồng trà /False1", "Lục trà /False1", "Ô Long trà. /True1");
end;

function False1()
	Say("Không đúng rồi! Cho muội thêm 1 lần cơ hội, suy nghĩ thật kỹ nhé!.", 3, "Hồng trà /False1", "Lục trà /False1", "Ô Long trà. /True1");
end;

function True1()
	Msg2Player("Dùng xong chén trà thứ 2, trả lời câu hỏi thứ 2. ")
	Say("Khá lắm! Mời uống ly trà thứ 2: Ly này là Bách Hoa Trà được phối hợp với lục trà và các loài hoa nhài, hoa hồng, tường vi, thu cúc, chi tử, mộc tê...Hương trà hòa quyện với hương hoa thành một thể. Muội có biết dùng loại nước gì để pha trà không?", 3, "Nước mưa tháng 3 /False2", "Suối ở Thâm sơn /False2", "Tuyết trên hoa mai /True2");
end;

function False2()
	Say("Trả lời sai rồi, hãy thử lại đi!", 3, "Nước mưa tháng 3 /False2", "Suối ở Thâm sơn /False2", "Tuyết trên hoa mai /True2");
end;

function True2()
	Msg2Player("Ngươi hãy uống ly trà cuối cùng đi rồi trả lời câu hỏi thứ 3 ")
	Say("Xem ra muội cũng còn chút thông minh. Ly cuối cùng là Hầu Khôi Trà, loại trà này mọc trên núi cao chót vót rừng sâu núi thẳm.Con người không thể hái về, chỉ có thể huấn luyện loài khỉ lên núi hái về, từ đó mới có câu chuyện là Hầu khôi, với muôn vàn vất vả mới có được loại lục trà quý hiếm. Muội có biết nơi sản xuất Hầu Khôi Trà ở đâu không?", 3, "Thái Bình, Huy Châu /True3", "Núi Động Đình Quân /False3", "Tây Hồ, Hàng Châu /False3");
end;

function False3()
	Say("Có phải muội nhớ nhầm chăng? Hãy nghĩ lại đi!", 3, "Thái Bình, Huy Châu /True3", "Núi Động Đình Quân /False3", "Tây Hồ, Hàng Châu /False3");
end;

function True3()
	Talk(1,"","Ngươi có thể tiếp tục thử thách, vị tiếp theo là Sư muội <color=Red>Tần ỷ Phong<color> ở <color=Red>Nghênh Khách Thạch<color>")
	Uworld36 = SetByte(GetTask(36),1,20)
	SetTask(36, Uworld36)
	AddNote("Bạn trả lời chính xác 3 câu hỏi về trà, qua ải thứ nhất. ")
	Msg2Player("Trả lời đúng 3 câu hỏi về trà coi như ngươi đã qua cửa ải thứ nhất, hãy đến ' Nghênh Khách Thạch' gặp sư muội Tần ỷ Phong để nhận thử thách tiếp theo ")
end;
