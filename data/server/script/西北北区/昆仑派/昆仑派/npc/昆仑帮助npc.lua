--昆仑派帮助NPC
-- 记住需要加入GetTask(9) == 127的容错（尚未加）
-- By: Dan_Deng(2003-12-01)

function main(sel)
	UTask_kl = GetTask(9)
	player_faction = GetFaction()
	if (player_faction == "昆仑派") then		-- 本门弟子
		RestoreLife()		-- 本门免费治疗
		RestoreMana()
		RestoreStamina()
		Say("Lão phu đã ở bổn môn mấy mươi năm, chứng kiến bao nhiêu sự thay đổi, biết rõ điều nên nói sẽ nói, điều gì không nói được thì đừng bao giờ truy tìm căn cội",4,"Tìm hiểu điển cố bổn môn/faction","Tìm hiểu các vị tôn trưởng/member","Tìm hiểu nhiệm vụ /task_get","Không hỏi nữa!/nothing")
	elseif (UTask_kl >= 70*256) then				-- 本门出师
		Say("Hiếm khi gặp được những đồng môn đã thành nghệ quay lại nơi đây. Nhìn các ngươi nhập môn, rồi lại thấy các ngươi thành nghệ hành tẩu giang hồ, không thể không cảm thấy thời gian trôi nhanh như tên",4,"Ôn lại chuyện năm xưa bổn môn/faction","Nhìn lại đạo hữu năm xưa/member","Ta còn có thể giúp gì không/task_get","Không hỏi nữa!/nothing")
	elseif (player_faction ~= "") then			-- 非本门出师、其它门派（门派不为空即指非新手）
		Say("Hoan nghênh đã đến Côn Lôn phái, đường xa vất vả đến đây, không biết có điều gì chỉ giáo?",3,"Tìm hiểu quý phái/faction","Tìm hiểu các vị đạo trưởng/member","Không hỏi nữa!/nothing")
	else													-- 新手
		Say("Côn Lôn phái Đạo pháp tổ tiên, rất hoan nghênh quý vị tham quan học nghệ ",4,"Tìm hiểu quý phái/faction","Tìm hiểu các vị đạo trưởng/member","Tìm hiểu điều kiện nhập môn/task_get","Không hỏi nữa!/nothing")
	end
end

----------------- 门派介绍部份 ----------------------------
function faction()
	Say("Vậy thì ngươi muốn được giới thiệu phương diện nào của bổn môn? ",5,"Khởi nguyên môn phái/F1","Vị trí địa lý /F2","Địa vị giang hồ /F3","Đặc sắc môn phái/F4","Không hỏi nữa!/nothing")
end

function F1()
	Say("Côn Lôn phái ở tận Tây Vực, tuy được sáng lập đã lâu nhưng sau khi Sư Tổ khai phái qua đời, trong phái không có ai là xuất chúng. Mãi cho đến hơn trăm năm trước, Côn Luân phái xuất hiện một vị kỳ nhân. Người này không những tạo được uy danh lừng lẫy trong võ lâm Trung Nguyên mà còn giúp tên tuổi của Côn Luân bắt đầu lan rộng khắp võ lâm.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F2()
	Say("Côn Lôn Sơn toạ lạc tại Tân Cương, giao giới của Thanh Hải, lại có được địa vị huy hoàng của 'Vạn Sơn Chi Tổ', được xem là 'Trung Quốc đệ nhất sơn'",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F3()
	Say("Bổn phái tuy xa tận Tây Vực, nhưng vẫn hy vọng có thể đạt được địa vị tương xứng tại Trung Nguyên, hiện tại đã dần bình đẳng địa vị với Thiếu Lâm, Võ Đang và Nga Mi",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F4()
	Say("Bổn phái đệ tử có cả nam nữ,tín phục đạo giáo. Đệ tử được phép hôn phối, không cấm ăn mặn. Đặc điểm lớn nhất của bổn phái có 2 điều: 1 là dã tâm, 2 là bề ngoài có vẻ chính nhân quân tử, nhưng bên trong cực kỳ nham hiểm xảo trá, nội bộ đồng môn cũng không tín nhiệm lẫn nhau, loại trừ lẫn nhau, tranh quyền tước vị. Ngươitại bổn môn nói năng phải luôn cẩn thận, bất cứ chuyện gì cũng không nên nhiều lời",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

----------------- 成员介绍部份 ----------------------------
function member()
	Say("Vậy ngươi muốn được giới thiệu vị nào của bổn môn?",11,"Chưởng môn Tuyền Cơ Tử /Mxuan","Thanh Liên Tử /Mqing","Ngọc Hoành Tử /Myu","Chu Khuyết/Mzhu","Đồng Tịch Nhan/Mtong","Tiểu Hàn/Mxiao","Thán Tức Lão Nhân/Mtan","Trần Tâm/Mxin","Trần Duyên/Myuan","Trần Niệm/Mnian","Không hỏi nữa!/nothing")
end

function Mxuan()
	Say("Chưởng môn Tuyền Cơ Tử   Vị trí: Chính điện   Tọa độ: 190,196<enter> Đầy rắc dã tâm, ngoài mặt ra vẻ quân tử nhũn nhặn, thực tế tâm hiểm độc ác, chưa đạt mục đích không từ mọi thủ đoạn. ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mqing()
	Say("Thanh Liên Tử   Vị trí: Tử Vi điện   Tọa độ: 186/199<enter>Là người ích kỷ, mục đích lớn nhất muốn làm chưởng môn Côn Lôn Phái, vì đạt mục đích, không tiếc lợi dụng lẫn nhau với Ngọc Hoành Tử ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Myu()
	Say("Ngọc Hoành Tử  Vị trí: Thiên Vi điện   Tọa độ: 195/195<enter>Là người có lòng đố kỵ cao, bao gồm cả đệ tử của mình. Vì muốn đạt được chức chưởng môn của Côn Lôn Phái nên lợi dụng  lẫn nhau với Thanh Liên Tử, thực chất ai cũng mang dã tâm.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mzhu()
	Say("Chu Khuyết    Vị trí:  Bên trong Đại môn        Tọa độ: 198/200<enter>Đại Đệ Tử của Tuyền Cơ Tử, tính tình lãnh đạm, nham hiểm đố kỵ. Bị Bạch Doanh Doanh của Ngũ Độc giáo lợi dụng",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mtong()
	Say("Đồng Tịch Nhan   Vị trí: hậu Hoa viên   Tọa độ: 178,195<enter> con gái Tuyền Cơ Tử, người trong trắng ngây thơ, tâm tính lương thiện",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mxiao()
	Say("Tiểu Hàn   Vị trí: Tịch Nhan đình   Tọa độ: 184,196<enter> a hoàn của Đồng Tịch Nhan, là một cô gái nhỏ nhắn, thông minh lanh lợi. ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mtan()
	Say("Thán Tức Lão Nhân   Vị trí: phòng Đệ tử   Tọa độ: 191,201<enter> Chưởng môn của đời trước, sư phụ của 3 người Tuyền Cơ Tử, Thanh Liên Tử và Ngọc Hoành Tử. Ngày trước lúc đương nhiệm Chưởng môn, bản tính tàn nhẫn, đối đãi môn đồ thô bạo vô ơn, khiến 3 đồ đệ uất hận rắp kế hãm hại ra nông nổi này. Nhưng vì 3 đồ đệ nghi sợ lẫn nhau, nên không dám hại chết lão",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mxin()
	Say("Trần Tâm   Vị trí: Quãng trường   Tọa độ: 189,197   Phụ trách: Giao dịch binh khí ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Myuan()
	Say("Trần Duyên   Vị trí: Quãng trường   Tọa độ: 193,195   Phụ trách: Giao dịch trang bị ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function Mnian()
	Say("Trần Niệm   Vị trí: Quãng trường   Tọa độ: 193,197   Phụ trách: Giao dịch Dược phẩm",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

----------------- 任务介绍部份 ----------------------------
function task_get()
	UTask_kl = GetTask(9)
	if (UTask_kl < 10*256) then	-- 未入门
		Say("Ngươi hiện chưa nhập môn, muốn nhập môn đến các Tân Thủ thôn gặp Đệ tử tiếp dẫn của bổn phái là được",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_enroll","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_kl >= 10*256) and (UTask_kl < 20*256) then
		Say("Ngươi hiện đang tiến hành là nhiệm vụ hái thuốc.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L10","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_kl >= 20*256) and (UTask_kl < 30*256) then
		Say("Ngươi hiện đang tiến hành là nhiệm vụ xương đầu con lạc đà.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L20","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_kl >= 30*256) and (UTask_kl < 40*256) then
		Say("Ngươi hiện đang tiến hành là nhiệm vụ dạ minh châu.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L30","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_kl >= 40*256) and (UTask_kl < 50*256) then
		Say("Ngươi hiện đang tiến hành là nhiệm vụ huyết hồn thần kiếm.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L40","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_kl >= 50*256) and (UTask_kl < 60*256) then
		Say("Ngươi hiện đang tiến hành là nhiệm vụ huyệt quái nhân.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L50","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_kl >= 60*256) and (UTask_kl < 70*256) then
		Say("Ngươi hiện đang tiến hành là nhiệm vụ ngũ sắc thạch.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L60","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_kl >= 70*256) and (UTask_kl < 80*256) then
		Say("Ngươi hiện đang tiến hành là nhiệm vụ trùng phản sư môn.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_return","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	else
		Say("Hiện tại ngươi có thể tự do ra vào môn phái, tạm thời chưa có nhiệm vụ mới!",3,"Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	end
end

function T_all()
	Say("Muốn tìm hiểu nhiệm vụ gì?",10,"Nhiệm vụ nhập môn/T_enroll","Nhiệm vụ hái thuốc/T_L10","Nhiệm vụ xương đầu con lạc đà/T_L20","Nhiệm vụ dạ minh châu/T_L30","Nhiệm vụ băng huyệt/T_L40","Nhiệm vụ huyết hồn thần kiếm/T_L50","Nhiệm vụ ngũ sắc thạch/T_L60","Nhiệm vụ trùng phản sư môn/T_return","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function T_enroll()
	Talk(1,"t_all","Muốn nhập môn học nghệ, chỉ vần thuộc hệ Thổ, đẳng cấp đến 10, chưa gia nhập môn phái nào. Đến đối thaọi với đệ tử bổn môn ở các Tân thủ thôn là được. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư ")
end

function T_L10()
	Talk(4,"t_all","Sau khi nhập môn và đẳng cấp đã đạt đến 10, ngươi có thể tiếp nhận nhiệm vụ hái thuốc. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Phụng Kiếm Đệ tử, học được võ công Côn Lôn Đao pháp, Côn Lôn Kiếm pháp, Thúc Phược Chú, Thanh Phong phù ","Bước 1: Đến Tịch Nhan đình gặp Tiểu Hàn, tiếp nhận nhiệm vụ. Đến Dược Vương cốc hái đủ 5 loại Tử Mục Túc, Địa Cẩm Thảo, Thiến Thảo, Hổ Nhĩ thảo và Linh Chi","Bước 2: Đến Dược Vương Cốc đánh quái, sẽ lấy đủ dược liệu","Bước 3: Mang 5 loại dược liệu về giao cho Tiểu Hàn, hoàn thành nhiệm vụ.")
end

function T_L20()
	Talk(4,"t_all","Sau khi hoàn thành nhiệm vụ hái thuốc và đẳng cấp đạt đến 20, ngươi có thể tiếp nhận nhiệm vụ Xương đầu Lạc đà. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Tử Vi Hộ Pháp, học được võ công Ki Bán Phù ","Bước 1: Đến trước phòng Đệ tử gặp Thán Tức Lão Nhân, tiếp nhận nhiệm vụ, đi lấy về Xương đầu Lạc đà.","Bước 2: Đến tầng 1 Dược Vương động, đánh bại Thổ phỉ, lấy được Xương đầu Lạc đà.","Bước 3: Trở về phòng Đệ tử, giao Xương đầu Lạc đà cho Thán Tức Lão Nhân, hoàn thành nhiệm vụ.")
end

function T_L30()
	Talk(4,"t_all","Sau khi hoàn thành nhiệm Xương đầu Lạc đà và đẳng cấp đạt đến 30, ngươi có thể tiếp nhận nhiệm vụ Dạ Minh Châu. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Thái Vi Hộ pháp, học được võ công: Nhất Khí Tam Thanh, Bắc Minh Đáo Hải, Thiên Tế Tấn Lôi, Thiên Thanh Địa Trọc","Bước 1: Đến đại môn gặp Chu Khuyết, tiếp nhận nhiệm vụ. Đến Dược Vương cốc, vào Tuyết Báo động tìm Dạ Minh Châu.","Bước 2: Đến tầng 1 Tuyết Báo động, đánh bại Tuyết Báo, lấy được 3 viên Dạ Minh Châu","Bước 3: Trở về Côn Lôn phái, giao 3 viên Dạ Minh Châu cho Chu Khuyết, hoàn thành nhiệm vụ.")
end

function T_L40()
	Talk(4,"t_all","Sau khi hoàn thành nhiệm Dạ Minh Châu và đẳng cấp đạt đến 40, ngươi có thể tiếp nhận nhiệm vụ Huyết Hồn Thần Kiếm. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Thiên Vi Hộ pháp, học được võ công Khi Hàn Ngạo Tuyết, Khí Tâm phù ","Bước 1: Đến Tử Vi điện gặp Thanh Liên Tử, tiếp nhận nhiệm vụ, đến Kiến Tính phong tìm Huyết Hồn Thần Kiếm.","Bước 2: Đến Kiến Tính phong sơn động đánh bại sơn tặc Tiều đầu mục và sơn tặc đầu lĩnh, lấy được chìa khóa mở bảo rương lấy Huyết Hồn Thần Kiếm","Bước 3: Trở về Tử Vi điện, giao Huyết Hồn Thần Kiếm cho Thanh Liên Tử, hoàn thành nhiệm vụ.")
end

function T_L50()
	Talk(5,"t_all","Sau khi hoàn thành nhiệm vụ Huyết Hồn Thần Kiếm và đẳng cấp đạt đến 50, ngươi có thể tiếp nhận nhiệm vụ băng huyệt Quái nhân. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Thụ Phù Thiên Tướng, học được võ công Cuồng Phong Sâu Điện, Mê Tung ảo ảnh","Bước 1: Đến Thiên Vi điện gặp Ngọc Hoành Tử, tiếp nhận nhiệm vụ, đến Băng lao thu phục Quái nhân.","Bước 2: Đến Băng huyệt động, đánh bại 5 tên Tuyết Quái, tìm thấy Băng lao","Bước 3: Đánh bại Quái nhân trong Băng lao, lấy được 1 núa tóc","Bước 4: Trở về Thiên Vi điện, gặp Ngọc Hoành Tử phục mệnh, hoàn thành nhiệm vụ.")
end

function T_L60()
	Talk(6,"t_all","Sau khi hoàn thành nhiệm vụ Quái nhân và đẳng cấp đạt đến 50, ngươi có thể tiếp nhận nhiệm vụ Ngũ Sắc thạch. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Tiên Phù Chân Quân, thuận lợi xuất sư.","Bước 1: Đến Chính điện gặp Chưởng môn Tuyền Cơ Tử, tiếp nhận nhiệm vụ, đi tìm Ngũ Sắc thạch.","Bước 2: Đến Hoàng Hà Nguyên đầu, gặp1 lão già, biết được Ngũ Sắc thạch được giấu trong Lưu Tiên động, cần tìm 5 chiếc 'Thiên tỏa'","Bước 3: Vào Lưu Tiên động, tại mỗi tầng đánh bại 1 tên giữ chìa khóa, lấy được đủ chiếc chìa khóa","Bước 4: Đến mật thất ở tầng cuối cùng dùng 5 chiếc chìa khóa mở Bảo rương, lấy được Ngũ Sắc thạch.","Bước 5: Trở về Chính điện, giao Ngũ Sắc thạch cho Chưởng môn, hoàn thành nhiệm vụ.")
end

function T_return()
	Talk(3,"t_all","Thông qua trùng phản sư môn, ngươi được phong là Hộ Phái Chân Quân, học được tuyệt học trấn phái Ngũ Lôi Chánh Pháp, Sương Ngạo Côn Lôn","Bước 1: Sau khi đẳng cấp đạt đến 60, đến Chính điện gặp Tuyền Cơ Tử, xin trùng phản Côn Lôn.","Bước 2: giao nạp 50000 ngân lượng, trùng phản Côn Lôn phái.")
end

----------------- 结束 ---------------------------
function nothing()
end
